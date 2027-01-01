//! DBY-W09 has distinct recovery and recovery_ramdisk partitions.
#[cfg(target_os = "android")]
use super::*;
use crate::image;
use anyhow::{Context as _, Result, ensure};
use sha2::{Digest, Sha256};
use std::io::Cursor;
#[cfg(target_os = "android")]
use std::os::unix::fs::FileTypeExt;

#[cfg(target_os = "android")]
const NAME: &str = "recovery_ramdisk";
const SIZE: u64 = 32 << 20;

// Match the DBY 4.2 header except the ramdisk size and Android boot ID.
// The boot ID detects corruption. It does not authenticate the publisher.
fn validate(bytes: &[u8]) -> Result<()> {
    ensure!(
        bytes.len() == SIZE as usize,
        "DBY: expected a full 32 MiB image"
    );
    let mut header = bytes[..2048].to_vec();
    let size = u32::from_le_bytes(header[16..20].try_into()?);
    header[16..20].fill(0);
    header[576..608].fill(0);
    ensure!(
        format!("{:x}", Sha256::digest(&header))
            == "920aa66502d98eb300fbdab582c6bc634c4703270558c678ec2e490889e708d9",
        "DBY: wrong header"
    );
    let data = bytes[2048..]
        .get(..size as usize)
        .context("DBY: truncated ramdisk")?;
    ensure!(
        data.starts_with(&[0x1f, 0x8b]) && bytes[2048 + data.len()..].iter().all(|&b| b == 0),
        "DBY: invalid compression or padding"
    );
    let id = sha1::Sha1::new()
        .chain_update(0u32.to_le_bytes())
        .chain_update(data)
        .chain_update(size.to_le_bytes())
        .chain_update(0u32.to_le_bytes())
        .finalize();
    ensure!(
        bytes[576..596] == id[..] && bytes[596..608] == [0; 12],
        "DBY: wrong boot ID"
    );
    crate::upgrade::check(bytes, "HWDBY")
}

#[cfg(target_os = "android")]
fn board() -> Result<()> {
    ensure!(
        fs::read_to_string("/skyward/dby-ui")?.trim() == "DBY-W09"
            && own_codename()? == "HWDBY"
            && skyward_vab::current_slot()?.is_none(),
        "DBY: unexpected device or slot"
    );
    Ok(())
}

#[cfg(target_os = "android")]
fn physical(name: &str) -> Result<PathBuf> {
    let path = fs::canonicalize(Path::new(skyward_block::BY_NAME).join(name))?;
    ensure!(
        path.parent() == Some(Path::new("/dev/block"))
            && path.metadata()?.file_type().is_block_device(),
        "DBY: not a block device"
    );
    let node = Path::new("/sys/class/block").join(path.file_name().context("block name")?);
    ensure!(node.join("partition").is_file(), "DBY: not a partition");
    let entry = format!("PARTNAME={name}");
    ensure!(
        fs::read_to_string(node.join("uevent"))?
            .lines()
            .any(|s| s == entry),
        "DBY: partition mismatch"
    );
    if name == NAME {
        ensure!(
            path == Path::new("/dev/block/sda20") && skyward_block::size_bytes(&path)? == SIZE,
            "DBY: wrong recovery partition"
        );
    }
    Ok(path)
}

#[cfg(target_os = "android")]
fn available(path: &Path, size: u64) -> Result<bool> {
    let node = Path::new("/sys/class/block").join(path.file_name().context("block name")?);
    let dev = fs::read_to_string(node.join("dev"))?;
    Ok(size > 0
        && size <= skyward_block::size_bytes(path)?
        && !skyward_block::read_only(path)?
        && fs::read_dir(node.join("holders"))?.next().is_none()
        && !fs::read_to_string("/proc/self/mountinfo")?
            .lines()
            .any(|line| line.split_whitespace().nth(2) == Some(dev.trim())))
}

#[cfg(target_os = "android")]
fn scan(size: u64, recovery: bool) -> Result<Vec<image::Candidate>> {
    let mut entries = Vec::new();
    for e in fs::read_dir("/sys/class/block")? {
        let dir = e?.path();
        if !dir.join("partition").is_file() {
            continue;
        }
        let Ok(event) = fs::read_to_string(dir.join("uevent")) else {
            continue;
        };
        let Some(name) = event
            .lines()
            .find_map(|line| line.strip_prefix("PARTNAME="))
        else {
            continue;
        };
        let capacity = fs::read_to_string(dir.join("size"))?
            .trim()
            .parse::<u64>()?
            .checked_mul(512)
            .context("partition size")?;
        let fits = (name != NAME || recovery)
            && physical(name)
                .and_then(|path| available(&path, size))
                .unwrap_or(false);
        let target = Target {
            name: name.into(),
            place: Place::Single,
            likely: recovery && name == NAME,
        };
        entries.push(image::Candidate {
            target,
            capacity,
            fits,
        });
    }
    ensure!(
        entries.iter().any(|c| c.target.name == NAME),
        "DBY: incomplete partition inventory"
    );
    let count = entries.len();
    match skyward_lp::read(&Path::new(skyward_block::BY_NAME).join("super"), 0) {
        Ok(md) => {
            for part in md.partitions {
                let capacity = part.bytes();
                let target = Target {
                    name: part.name,
                    place: Place::Logical,
                    likely: false,
                };
                entries.push(image::Candidate {
                    target,
                    capacity,
                    fits: false,
                });
            }
        }
        Err(e) => {
            let _ = kmsg(&format!("DBY: logical inventory unavailable: {e:#}"));
        }
    }
    entries.sort_by_key(|c| {
        (
            !c.target.likely,
            c.target.place == Place::Single,
            c.target.name.clone(),
        )
    });
    let _ = kmsg(&format!(
        "DBY IMG: {count} physical, {} logical, {} selectable",
        entries.len() - count,
        entries.iter().filter(|c| c.fits).count()
    ));
    Ok(entries)
}

#[cfg(target_os = "android")]
pub(super) fn flash(ctx: &mut Context, image: &Image) -> Result<Done> {
    board()?;
    let size = image.layout.size;
    let mut file = BufReader::with_capacity(1 << 20, File::open(fuse::PACKAGE)?);
    let mut pinned = None;
    if !image.layout.sparse
        && size == SIZE
        && matches!(image.kind, ImageKind::Boot { kernel: false, .. })
    {
        let mut bytes = Vec::with_capacity(SIZE as usize);
        (&mut file).take(SIZE + 1).read_to_end(&mut bytes)?;
        if validate(&bytes).is_ok() {
            pinned = Some(bytes);
        }
    }
    let partitions = scan(size, pinned.is_some())?;
    ctx.send(Event::Image {
        kind: image.kind,
        size,
        partitions: partitions.clone(),
    });
    match ctx.commands.recv() {
        Ok(Command::Flash { partition, slots }) if slots.is_empty() => {
            let candidate = partitions
                .iter()
                .find(|p| p.fits && p.target.name == partition && p.target.place == Place::Single)
                .context("DBY: unavailable target")?;
            if let Some(reason) = short_of_charge(ctx.origin)? {
                return Ok(Done::Decided(Outcome::Refused(reason)));
            }
            board()?;
            let path = physical(&partition)?;
            ensure!(
                available(&path, size)? && skyward_block::size_bytes(&path)? == candidate.capacity,
                "DBY: busy or changed partition"
            );
            let _ = kmsg(&format!("DBY IMG writing {size} bytes to {partition}"));
            if partition == NAME {
                let bytes = pinned.context("DBY: unverified ramdisk")?;
                write_image(
                    ctx,
                    &mut Cursor::new(bytes),
                    &Layout::whole(SIZE),
                    &[path],
                    false,
                )?;
            } else {
                if partition == "super" {
                    image::check_super(
                        &mut image::Expanded::new(&mut file, &image.layout),
                        candidate.capacity,
                    )?;
                }
                write_image(ctx, &mut file, &image.layout, &[path], false)?;
            }
            let _ = kmsg(&format!("DBY IMG verified {partition}"));
            Ok(Done::Decided(Outcome::Flashed { partition, slots }))
        }
        Ok(Command::Cancel) | Err(_) => Ok(Done::Decided(Outcome::Cancelled)),
        _ => bail!("DBY: invalid partition or slot"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dby_rejects_wrong_size_and_header() {
        assert!(validate(&[]).is_err());
        assert!(validate(&vec![0; SIZE as usize]).is_err());
    }

    #[test]
    #[ignore = "requires a local DBY Skyward image"]
    fn dby_release() -> Result<()> {
        let mut bytes = std::fs::read(std::env::var("DBY_IMAGE")?)?;
        let img = image::open(&mut Cursor::new(&bytes), bytes.len() as u64)?;
        assert!(matches!(img.kind, crate::ImageKind::Boot { kernel: false, .. }));
        validate(&bytes)?;
        for offset in [0, 16, 576, 2048, 4096, bytes.len() - 1] {
            bytes[offset] ^= 1;
            assert!(validate(&bytes).is_err());
            bytes[offset] ^= 1;
        }
        Ok(())
    }
}
