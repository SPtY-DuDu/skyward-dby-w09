//! Where what the pages keep between starts lives: the settings, and the
//! WLAN networks joined with their passwords, each in a file of the
//! recovery's own on /metadata, which every phone here has, which needs no
//! screen lock to open, and which is there before the data partition opens,
//! in fastboot too. Skyward keeps /metadata read-only; it is writable only
//! while a file is written.

use anyhow::{Context, Result};
use skyward_block::mount;
use skyward_net::saved::SavedNetworks;
use skyward_ui::settings::{Kept, Settings};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt};
use std::path::Path;

const METADATA: &str = "/metadata";
const FOLDER: &str = "/metadata/skyward";
const FILE: &str = "/metadata/skyward/settings.json";
/// The networks joined. Their passwords are in it, so it is root's alone
/// to read and to write.
const NETWORKS: &str = "/metadata/skyward/networks.json";
const NETWORKS_MODE: u32 = 0o600;

/// What the settings file holds. The recovery starts as well where it
/// cannot be read, as with /metadata damaged, so why goes to the kernel
/// log.
pub fn read() -> Result<Kept> {
    match with_store(false, read_file) {
        Ok(kept) => Ok(kept),
        Err(e) => {
            skyward_sys::kmsg(&format!("the settings were not read: {e:#}"))?;
            Ok(Kept::Unreadable)
        }
    }
}

fn read_file() -> Result<Kept> {
    match read_store(FILE) {
        Ok(text) => match Settings::read(&text) {
            Ok(settings) => Ok(Kept::Held(Box::new(settings))),
            Err(e) => {
                skyward_sys::kmsg(&format!("{FILE} does not read as settings, and is written afresh: {e:#}"))?;
                Ok(Kept::Nothing)
            }
        },
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Kept::Nothing),
        Err(e) => Err(e).with_context(|| format!("read {FILE}")),
    }
}

/// What the file of networks holds, read as the settings are.
pub fn read_networks() -> Result<Kept<SavedNetworks>> {
    match with_store(false, read_networks_file) {
        Ok(kept) => Ok(kept),
        Err(e) => {
            skyward_sys::kmsg(&format!("the networks kept were not read: {e:#}"))?;
            Ok(Kept::Unreadable)
        }
    }
}

fn read_networks_file() -> Result<Kept<SavedNetworks>> {
    match read_store(NETWORKS) {
        Ok(text) => match SavedNetworks::read(&text) {
            Ok(networks) => Ok(Kept::Held(Box::new(networks))),
            Err(e) => {
                skyward_sys::kmsg(&format!("{NETWORKS} does not read as networks, and is written afresh: {e:#}"))?;
                Ok(Kept::Nothing)
            }
        },
        // A file is written even with no network to keep, so that one
        // missing later tells of a /metadata made afresh.
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Kept::Nothing),
        Err(e) => Err(e).with_context(|| format!("read {NETWORKS}")),
    }
}

/// Write `settings` whole: into a file beside theirs, flushed, then moved
/// over it, with /metadata writable only meanwhile.
pub fn write(settings: &Settings) -> Result<()> {
    write_whole(FILE, &settings.text(), None)
}

/// Write `networks` whole, as the settings are written, into a file no one
/// but root reads.
pub fn write_networks(networks: &SavedNetworks) -> Result<()> {
    write_whole(NETWORKS, &networks.text(), Some(NETWORKS_MODE))
}

fn write_whole(file: &str, text: &str, mode: Option<u32>) -> Result<()> {
    if dby() {
        return with_store(true, || write_file(path(file), text, Some(0o600)));
    }
    with_metadata(|| {
        skyward_vab::metadata_writable(true)?;
        let wrote = write_file(file, text, mode);
        let back = skyward_vab::metadata_writable(false);
        wrote?;
        back
    })
}

/// Write `text` into a file beside `file`, then move it over `file`. With a
/// `mode`, the file is made anew with it, so that what an earlier write
/// left behind lends it no other.
fn write_file(file: &str, text: &str, mode: Option<u32>) -> Result<()> {
    let writing = format!("{file}.new");
    let folder = Path::new(file).parent().context("settings parent")?;
    if !dby() {
        fs::create_dir_all(folder)?;
    }
    let mut made = match mode {
        None => File::create(&writing).with_context(|| format!("make {writing}"))?,
        Some(mode) => {
            match fs::remove_file(&writing) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(e).with_context(|| format!("take away {writing}")),
                _ => {}
            }
            OpenOptions::new().write(true).create_new(true).mode(mode).open(&writing).with_context(|| format!("make {writing}"))?
        }
    };
    made.write_all(text.as_bytes()).with_context(|| format!("write {writing}"))?;
    made.sync_all().with_context(|| format!("write {writing}"))?;
    fs::rename(&writing, file).with_context(|| format!("move {writing} over {file}"))?;
    File::open(folder).and_then(|folder| folder.sync_all()).with_context(|| format!("write {FOLDER}"))
}

/// Do `work` on /metadata, mounted read-only for the moment where it is not
/// mounted, as in fastboot, and taken away again after.
fn with_metadata<T>(work: impl FnOnce() -> Result<T>) -> Result<T> {
    let at = Path::new(METADATA);
    if mount::is_mount_point(at)? {
        return work();
    }
    mount::mount_ro(&Path::new(skyward_block::BY_NAME).join("metadata"), at)?;
    let done = work();
    mount::umount(at)?;
    done
}

// The recovery domain can manage cache_recovery_file on DBY, not /metadata.
// Do not leave cache mounted during installs, backups or fastboot.
const PRIVATE: &str = "/cache/recovery/skyward";
fn dby() -> bool {
    Path::new("/skyward/dby-ui").is_file()
}

fn path(file: &str) -> &str {
    if !dby() {
        file
    } else if file == NETWORKS {
        "/cache/recovery/skyward/networks.json"
    } else {
        "/cache/recovery/skyward/settings.json"
    }
}

fn read_store(file: &str) -> std::io::Result<String> {
    use std::io::Read;
    if !dby() {
        return fs::read_to_string(file);
    }
    let handle = OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(path(file))?;
    let info = handle.metadata()?;
    if !info.is_file() || info.uid() != 0 || info.mode() & 0o077 != 0 || info.len() > 1048576 {
        return Err(ErrorKind::PermissionDenied.into());
    }
    let mut data = String::new();
    handle.take(1048577).read_to_string(&mut data)?;
    Ok(data)
}

fn with_store<T>(writing: bool, work: impl FnOnce() -> Result<T>) -> Result<T> {
    if !dby() {
        return with_metadata(work);
    }
    let cache = Path::new("/cache");
    let device = Path::new("/dev/block/by-name/cache");
    let owned = !mount::is_mount_point(cache)?;
    if owned {
        let flags = libc::MS_NOSUID | libc::MS_NODEV | libc::MS_NOEXEC | libc::MS_NOATIME
            | if writing { 0 } else { libc::MS_RDONLY };
        let rc = unsafe {
            libc::mount(c"/dev/block/by-name/cache".as_ptr(), c"/cache".as_ptr(), c"ext4".as_ptr(), flags, std::ptr::null())
        };
        if rc != 0 {
            return Err(std::io::Error::last_os_error()).context("mount cache");
        }
    }
    let result = (|| {
        let dev = fs::metadata(device)?.rdev();
        anyhow::ensure!(dev != 0 && fs::metadata(cache)?.dev() == dev, "wrong cache volume");
        for dir in ["/cache/recovery", PRIVATE] {
            if writing && !Path::new(dir).try_exists()? {
                fs::DirBuilder::new().mode(0o700).create(dir)?;
            }
            match fs::symlink_metadata(dir) {
                Ok(m) => {
                    anyhow::ensure!(m.is_dir() && m.dev() == dev, "invalid cache directory");
                    if dir == PRIVATE {
                        anyhow::ensure!(m.uid() == 0 && m.mode() & 0o077 == 0, "unsafe cache permissions");
                    }
                }
                Err(e) if !writing && e.kind() == ErrorKind::NotFound => break,
                Err(e) => return Err(e.into()),
            }
        }
        work()
    })();
    if owned {
        mount::umount(cache)?;
    }
    result
}

fn dby_header() -> Result<()> {
    use std::io::Read;
    let mut header = [0; 56];
    File::open("/dev/block/by-name/ramdisk")?.read_exact(&mut header)?;
    anyhow::ensure!(header[48..56] == *b"DBY77-R1", "需要 V77 启动选择器");
    Ok(())
}

pub(crate) fn dby_ready() -> Result<u32> {
    use anyhow::ensure;
    ensure!(dby(), "仅适用于 DBY-W09");
    dby_header()?;
    let root = Path::new("/data/local/skyward76");
    if !mount::is_mount_point(Path::new("/data"))? {
        skyward_crypto::data::open_without_credential(None)?;
    }
        let dev = fs::metadata("/dev/block/by-name/userdata")?.rdev();
        ensure!(dev != 0 && mount::is_mount_point(Path::new("/data"))? && fs::metadata("/data")?.dev() == dev, "请先打开内部存储");
        let parent = fs::symlink_metadata("/data/local")?;
        ensure!(parent.is_dir() && parent.uid() == 0 && parent.dev() == dev && parent.mode() & 0o022 == 0, "Invalid /data/local");
        let m = fs::symlink_metadata(root)?;
        ensure!(m.is_dir() && m.dev() == dev && m.uid() == 0 && m.mode() & 0o077 == 0, "副系统目录无效");
        for (file, size) in [("system.img",3122057216u64),("vendor.img",720900096),("odm.img",50589696),
                             ("hw_product.img",118784),("cache.img",64<<20),("metadata.img",32<<20)] {
            let m = fs::symlink_metadata(root.join(file))?;
            ensure!(m.is_file() && m.uid() == 0 && m.nlink() == 1 && m.dev() == dev && m.len() == size, "{file} 缺失或大小异常");
        }
        ensure!(fs::read(root.join("ready"))? == b"DBY76-L24-v116\n", "安装未完成");
    let m = fs::symlink_metadata(root.join("data.img"))?;
    let n = m.len() >> 30;
    ensure!(m.is_file() && m.uid()==0 && m.nlink()==1 && m.dev()==dev &&
        (4..=96).contains(&n) && m.len()==n<<30, "Data 镜像异常");
    Ok(n as u32)
}

const MARK: &[u8] = b"DBY76-L24-v116\n";
pub(crate) fn dby_default() -> Result<bool> {
    with_store(false, || {
        let p=Path::new(PRIVATE).join("default77");
        if !p.try_exists()? { return Ok(false); }
        let m=fs::symlink_metadata(&p)?;
        anyhow::ensure!(m.is_file() && m.len()==MARK.len() as u64 && fs::read(p)?==MARK,"启动设置异常");
        Ok(true)
    })
}

pub(crate) fn dby_set(second:bool, once:bool) -> Result<()> {
    anyhow::ensure!(dby(),"DBY-W09 only");
    if second { dby_ready()?; }
    if once { dby_header()?; }
    with_store(true, || {
        let dir=Path::new(PRIVATE);
        for name in ["boot76","primary77","pending77","next77.tmp"] {
            let p=dir.join(name);
            if p.try_exists()? { fs::remove_file(p)?; }
        }
        if once || second {
            let tmp=dir.join("next77.tmp");
            let mut f=OpenOptions::new().create_new(true).write(true).mode(0o600).open(&tmp)?;
            f.write_all(MARK)?;
            f.sync_all()?;
            let name=if !once {"default77"} else if second {"boot76"} else {"primary77"};
            fs::rename(tmp,dir.join(name))?;
        } else if dir.join("default77").try_exists()? {
            fs::remove_file(dir.join("default77"))?;
        }
        File::open(dir)?.sync_all()?;
        Ok(())
    })
}

pub(crate) fn dby_resize(new:u32) -> Result<u32> {
    let old=dby_ready()?;
    anyhow::ensure!((4..=96).contains(&new) && old!=new,"容量无变化或超出范围");
    let level=fs::read_to_string("/sys/class/power_supply/battery/capacity")?;
    anyhow::ensure!(level.trim().parse::<u32>()? >= 35,"请先充电到 35%");
    let result=std::process::Command::new("/system/bin/sh")
        .args(["-c",include_str!("../../../dby/dual/resize.sh"),"resize77"])
        .args([old.to_string(),new.to_string(),((old as u64)<<30).to_string(),((new as u64)<<30).to_string()])
        .output()?;
    if !result.status.success() {
        eprintln!("DBY resize: {} {}",String::from_utf8_lossy(&result.stdout),String::from_utf8_lossy(&result.stderr));
        anyhow::bail!("调整未完成，请检查剩余空间、占用和文件系统日志");
    }
    anyhow::ensure!(dby_ready()?==new,"容量回读不符");
    Ok(new)
}
