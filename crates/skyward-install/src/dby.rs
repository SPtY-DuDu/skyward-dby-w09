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
fn scan(size: u64, recovery: bool, is_super: bool) -> Result<Vec<image::Candidate>> {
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
        let fits = if is_super {
            name == "super" && whole::plan(&physical(name)?, size).is_ok()
        } else {
            name != "super" && (name != NAME || recovery)
            && physical(name)
                .and_then(|path| available(&path, size))
                .unwrap_or(false)
        };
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
    let is_super = matches!(image.kind, ImageKind::Super);
    if is_super {
        whole::inspect(&mut file, &image.layout)?;
        whole::plan(&physical("super")?, size)?;
    }
    let partitions = scan(size, pinned.is_some(), is_super)?;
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
                (is_super || available(&path, size)?) && skyward_block::size_bytes(&path)? == candidate.capacity,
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
            } else if partition == "super" {
                ensure!(is_super, "DBY: not a super image");
                whole::install(ctx, &mut file, &image.layout, &path)?;
            } else {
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

#[cfg(target_os = "android")]
mod whole {
    use super::*;
    use skyward_block::{devnum, dm, mount};
    use skyward_lp::{Extent, Metadata};

    pub(super) fn validate_layout(md: &Metadata, limit: u64) -> Result<()> {
        ensure!(md.damaged.is_empty() && md.block_devices.len() == 1, "DBY: damaged or split super");
        let dev = &md.block_devices[0];
        ensure!(dev.partition_name == "super" && dev.size <= limit && dev.size > 0, "DBY: incompatible super capacity");
        for name in ["system", "vendor", "odm", "hw_product"] {
            ensure!(md.partition(name).is_some_and(|p| p.bytes() > 0), "DBY: missing {name}");
        }
        let mut ranges = Vec::new();
        for p in &md.partitions {
            ensure!(matches!(p.name.as_str(), "system" | "vendor" | "odm" | "hw_product" | "cust")
                && p.attributes & skyward_lp::ATTR_DISABLED == 0, "DBY: unexpected logical partition {}", p.name);
            for &extent in &p.extents {
                let Extent::Linear { device: 0, sector, sectors } = extent else {
                    anyhow::bail!("DBY: unsupported logical extent");
                };
                let end = sector.checked_add(sectors).context("DBY: extent overflow")?;
                ensure!(sector >= dev.first_logical_sector && sectors > 0 && end <= dev.size / 512, "DBY: invalid extent");
                ranges.push((sector, end));
            }
        }
        ranges.sort_unstable();
        ensure!(ranges.windows(2).all(|w| w[0].1 <= w[1].0), "DBY: overlapping extents");
        Ok(())
    }

    pub(super) fn inspect(file: &mut BufReader<File>, layout: &Layout) -> Result<Metadata> {
        use std::io::{Seek, SeekFrom};
        let mut expanded = image::Expanded::new(file, layout);
        let md = skyward_lp::read_with(|offset, len| {
            expanded.seek(SeekFrom::Start(offset))?;
            let mut bytes = vec![0; len];
            expanded.read_exact(&mut bytes)?;
            Ok(bytes)
        }, 0)?;
        validate_layout(&md, layout.size)?;
        Ok(md)
    }

    fn holders() -> Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir("/sys/class/block/sda37/holders")? {
            names.push(entry?.file_name().into_string().map_err(|_| anyhow::anyhow!("DBY: invalid holder"))?);
        }
        names.sort();
        Ok(names)
    }

    pub(super) fn plan(path: &Path, size: u64) -> Result<Metadata> {
        ensure!(path == Path::new("/dev/block/sda37") && size > 0 && size <= skyward_block::size_bytes(path)?
            && !skyward_block::read_only(path)?, "DBY: wrong or read-only super");
        let parent = devnum(path)?;
        ensure!(mount::points_of(parent)?.is_empty(), "DBY: super mounted");
        let md = skyward_lp::read(path, 0)?;
        validate_layout(&md, skyward_block::size_bytes(path)?)?;
        let mut expected = Vec::new();
        for p in &md.partitions {
            let Some(number) = dm::status(&p.name)? else { continue };
            ensure!(dm::readonly(&p.name)? && mount::points_of(number)?.is_empty(),
                "DBY: unmount {} before flashing super", p.name);
            let lines = dm::table(&p.name)?;
            ensure!(lines.len() == p.extents.len(), "DBY: unexpected mapping");
            let mut start = 0;
            for (line, extent) in lines.iter().zip(&p.extents) {
                let Extent::Linear { sector, sectors, .. } = *extent else { anyhow::bail!("DBY: not linear") };
                ensure!(line.kind == "linear" && line.start == start && line.sectors == sectors
                    && line.text.trim() == format!("{}:{} {sector}", parent.0, parent.1), "DBY: stale mapping {}", p.name);
                start += sectors;
            }
            expected.push(format!("dm-{}", number.1));
        }
        expected.sort();
        ensure!(expected == holders()?, "DBY: unknown super holder");
        Ok(md)
    }

    fn rebuild(path: &Path, md: &Metadata) -> Result<()> {
        let device = devnum(path)?;
        for p in &md.partitions {
            if p.extents.is_empty() || dm::status(&p.name)?.is_some() { continue; }
            let targets = p.extents.iter().map(|extent| match *extent {
                Extent::Linear { sector, sectors, .. } => dm::Target::Linear { sectors, device, offset: sector },
                _ => unreachable!(),
            }).collect::<Vec<_>>();
            dm::create(&p.name, &targets, true)?;
        }
        Ok(())
    }

    pub(super) fn install(ctx: &Context, file: &mut BufReader<File>, layout: &Layout, path: &Path) -> Result<()> {
        let new = inspect(file, layout)?;
        let old = plan(path, layout.size)?;
        // Never force removal. If a device is opened after preview, stop before writing.
        let release = (|| -> Result<()> {
            for p in &old.partitions {
                if dm::status(&p.name)?.is_some() { dm::remove(&p.name)?; }
            }
            ensure!(available(path, layout.size)?, "DBY: super still busy");
            Ok(())
        })();
        if let Err(e) = release {
            rebuild(path, &old).context("DBY: could not restore mappings, reboot recovery")?;
            return Err(e);
        }
        write_image(ctx, file, layout, &[path.to_path_buf()], false)
            .context("DBY: super write failed, stay in recovery")?;
        // Never recreate the old table after a write has started.
        let actual = skyward_lp::read(path, 0)?;
        validate_layout(&actual, layout.size)?;
        ensure!(actual.partitions == new.partitions && actual.block_devices == new.block_devices,
            "DBY: super readback layout changed");
        rebuild(path, &actual).context("DBY: verified super, reboot recovery to rebuild maps")
    }
}

#[cfg(target_os = "android")]
pub fn dby_check_super(path: &Path) -> Result<()> {
    board()?;
    let mut file = BufReader::new(File::open(path)?);
    let len = file.get_ref().metadata()?.len();
    let img = image::open(&mut file, len)?;
    ensure!(matches!(img.kind, ImageKind::Super), "not a super image");
    let new = whole::inspect(&mut file, &img.layout)?;
    let old = whole::plan(&physical("super")?, img.layout.size)?;
    let entries = scan(img.layout.size, false, true)?;
    ensure!(entries.iter().filter(|c| c.fits).map(|c| c.target.name.as_str()).collect::<Vec<_>>() == ["super"], "DBY: no super target");
    println!("super selectable: {} bytes, {} -> {} logical partitions", img.layout.size, old.partitions.len(), new.partitions.len());
    Ok(())
}
