// SPDX-License-Identifier: AGPL-3.0-or-later
//! DBY's recovery init has already created these unsuffixed logical devices.
use anyhow::{ensure, Context, Result};
use skyward_block::{devnum, mount};
use std::{fs, os::unix::fs::FileExt, path::PathBuf};

pub const BASES: [&str; 5] = ["system", "vendor", "odm", "hw_product", "cust"];

fn paths(base: &str) -> Result<(PathBuf, PathBuf)> {
    ensure!(BASES.contains(&base), "unknown DBY partition {base}");
    Ok((PathBuf::from("/dev/block/mapper").join(base),
        PathBuf::from("/mnt").join(format!("dby-{base}"))))
}

/// DBY AOSP has no cust. Retain unreadable or stale entries as disabled
/// rows so a real fault is still visible.
pub fn listed() -> impl Iterator<Item = &'static str> {
    BASES.into_iter().filter(|&base| {
        base != "cust" || !matches!(
            fs::symlink_metadata("/dev/block/mapper/cust"),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound
        )
    })
}

fn filesystem(header: &[u8; 58]) -> Result<&'static str> {
    let erofs = header.starts_with(&0xe0f5e1e2u32.to_le_bytes());
    let ext = header[56..] == 0xef53u16.to_le_bytes();
    match (erofs, ext) {
        (true, false) => Ok("erofs"),
        (false, true) => Ok("ext4"),
        _ => anyhow::bail!("unknown or ambiguous DBY filesystem"),
    }
}

pub fn status(base: &str) -> Result<(String, bool)> {
    let (device, point) = paths(base)?;
    let number = devnum(&device)?;
    let busy = mount::is_mount_point(&point)?;
    if busy {
        ensure!(mount::points_of(number)?.contains(&point),
            "{} is occupied by another device", point.display());
    }
    Ok((point.display().to_string(), busy))
}

pub fn change(base: &str, on: bool) -> Result<()> {
    let (device, point) = paths(base)?;
    ensure!(fs::read_to_string("/skyward/dby-ui")?.trim() == "DBY-W09", "wrong device");
    let (_, active) = status(base)?;
    if active == on { return Ok(()); }
    if on {
        let number = devnum(&device)?;
        ensure!(mount::points_of(number)?.is_empty(), "{base} already mounted elsewhere");
        if !point.try_exists()? { fs::create_dir(&point)?; }
        ensure!(fs::symlink_metadata(&point)?.is_dir() && fs::read_dir(&point)?.next().is_none(),
            "{} is not an empty directory", point.display());
        let mut header = [0; 58];
        fs::File::open(&device)?.read_exact_at(&mut header, 1024)?;
        let kind = filesystem(&header)?;
        let mut options = ["ro", "nodev", "nosuid", "noexec"].map(String::from).to_vec();
        if kind == "ext4" {
            // Even a read-only ext4 mount can otherwise replay the journal.
            options.push("noload".into());
        }
        mount::mount(&device, &point, kind, &options)
            .with_context(|| format!("mount {base} read-only"))?;
    } else {
        // Normal umount refuses busy filesystems. Never force, detach or remove dm nodes.
        mount::umount(&point)?;
    }
    ensure!(status(base)?.1 == on, "unexpected mount state for {base}");
    Ok(())
}

/// AOSP fastbootd needs exclusive access to super and creates its own maps.
/// Never force-remove a device. Reboot recovery on exit to let init reread
/// current super metadata rather than replaying possibly stale extents.
pub fn handoff(release: bool) -> Result<()> {
    use skyward_block::dm;
    ensure!(fs::read_to_string("/skyward/dby-ui")?.trim() == "DBY-W09", "wrong device");
    let (major, minor) = devnum("/dev/block/by-name/super")?;
    let parent = format!("{major}:{minor}");
    let mut selected = Vec::new();
    for base in BASES {
        let (device, _) = paths(base)?;
        // AOSP 17 has no cust partition. Do not skip a present or stale map.
        if base == "cust" && dm::status(base)?.is_none() && !device.try_exists()? {
            continue;
        }
        selected.push(base);
        let number = devnum(&device)?;
        ensure!(dm::status(base)? == Some(number), "{base} changed");
        ensure!(dm::readonly(base)?, "{base} not read-only");
        ensure!(mount::points_of(number)?.is_empty(), "{base} is mounted");
        let lines = dm::table(base)?;
        ensure!(!lines.is_empty() && lines.iter().all(|line|
            line.kind == "linear" && line.text.split_whitespace().next() == Some(parent.as_str())),
            "{base} not a linear map of super");
    }
    if release {
        for base in selected {
            dm::remove(base).with_context(|| format!("release {base} for fastbootd"))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_known_unambiguous_headers_are_accepted() {
        let mut h = [0; 58];
        assert!(filesystem(&h).is_err());
        h[56..].copy_from_slice(&[0x53, 0xef]);
        assert_eq!(filesystem(&h).unwrap(), "ext4");
        h[..4].copy_from_slice(&[0xe2, 0xe1, 0xf5, 0xe0]);
        assert!(filesystem(&h).is_err());
        h[56..].fill(0);
        assert_eq!(filesystem(&h).unwrap(), "erofs");
    }
}
