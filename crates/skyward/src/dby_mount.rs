// SPDX-License-Identifier: AGPL-3.0-or-later
//! DBY's recovery init has already created these unsuffixed logical devices.
use anyhow::{ensure, Context, Result};
use skyward_block::{devnum, mount};
use std::{fs, path::PathBuf};

pub const BASES: [&str; 5] = ["system", "vendor", "odm", "hw_product", "cust"];

fn paths(base: &str) -> Result<(PathBuf, PathBuf)> {
    ensure!(BASES.contains(&base), "unknown DBY partition {base}");
    Ok((PathBuf::from("/dev/block/mapper").join(base),
        PathBuf::from("/mnt").join(format!("dby-{base}"))))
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
        let options = ["ro", "nodev", "nosuid", "noexec"].map(String::from);
        mount::mount(&device, &point, "erofs", &options)
            .with_context(|| format!("mount {base} read-only"))?;
    } else {
        // Normal umount refuses busy filesystems. Never force, detach or remove dm nodes.
        mount::umount(&point)?;
    }
    ensure!(status(base)?.1 == on, "unexpected mount state for {base}");
    Ok(())
}
