// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(dead_code)]
#[path = "../../skyward/src/dby_mount.rs"]
mod dby_mount;

#[cfg(target_os = "android")]
fn main() -> anyhow::Result<()> {
    use std::ptr::null;
    // SAFETY: a single-threaded test with static, NUL-terminated mount arguments.
    unsafe {
        if libc::unshare(libc::CLONE_NEWNS) != 0
            || libc::mount(null(), c"/".as_ptr(), null(), libc::MS_REC | libc::MS_PRIVATE, null()) != 0
            || libc::mount(c"tmpfs".as_ptr(), c"/mnt".as_ptr(), c"tmpfs".as_ptr(),
                libc::MS_NODEV | libc::MS_NOEXEC | libc::MS_NOSUID, c"mode=0700,size=1m".as_ptr().cast()) != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
    }
    use dby_mount::{listed, change, status};
    for bad in ["../vendor", "userdata", "data", "system_a", "/system"] {
        anyhow::ensure!(status(bad).is_err());
    }
    for base in listed() {
        anyhow::ensure!(!status(base)?.1, "{base} already mounted");
        change(base, true)?;
        change(base, true)?;
        let (point, mounted) = status(base)?;
        let info = std::fs::read_to_string("/proc/self/mounts");
        change(base, false)?;
        change(base, false)?;
        let info = info?;
        let ok = info.lines().any(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            fields.len() >= 4 && fields[1] == point && matches!(fields[2], "erofs" | "ext4")
                && ["ro", "nodev", "nosuid", "noexec"].iter().all(|opt| fields[3].split(',').any(|x| x == *opt))
        });
        anyhow::ensure!(mounted && ok && !status(base)?.1);
        println!("{base}: read-only mount and unmount OK");
        println!("{}", info.lines().find(|l| l.split_whitespace().nth(1) == Some(point.as_str())).unwrap());
    }
    Ok(())
}

#[cfg(not(target_os = "android"))]
fn main() { eprintln!("Android only"); }
