//! Read-only, bounded HTTPS reader. No scripts, cookies or local schemes.
use crate::http::{Servers, configured};
use anyhow::{Result, bail, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
};
use url::Url;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Text(String),
    Link(String, String),
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileOffer {
    pub url: String,
    pub name: String,
    pub bytes: Option<u64>,
}
pub enum Output {
    Page(String, Vec<Item>),
    Offer(FileOffer),
    Saved(String),
}
#[derive(Default)]
pub struct Progress {
    pub cancel: AtomicBool,
    pub bytes: AtomicU64,
}

fn checked(mut u: Url) -> Result<Url> {
    ensure!(
        u.scheme() == "https"
            && u.host_str().is_some()
            && u.username().is_empty()
            && u.password().is_none()
            && u.as_str().len() <= 4096,
        "仅支持 HTTPS，网址不能包含账号密码"
    );
    u.set_fragment(None);
    Ok(u)
}
fn decode(s: &str) -> String {
    let mut v = String::new();
    let mut rest = s;
    while let Some((a, b)) = rest.split_once('&') {
        v.push_str(a);
        rest = b;
        let end = b.as_bytes().iter().take(12).position(|&x| x == b';');
        if let Some(i) = end {
            let ch = match &b[..i] {
                "amp" => Some('&'),
                "quot" => Some('"'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "nbsp" => Some(' '),
                "apos" => Some('\''),
                x => x
                    .strip_prefix("#x")
                    .and_then(|h| u32::from_str_radix(h, 16).ok())
                    .or_else(|| x.strip_prefix('#')?.parse().ok())
                    .and_then(char::from_u32),
            };
            if let Some(c) = ch {
                v.push(c);
                rest = &b[i + 1..];
                continue;
            }
        }
        v.push('&')
    }
    v.push_str(rest);
    v.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn attribute(mut s: &str, field: &str) -> Option<String> {
    while !s.trim().is_empty() {
        s = s.trim_start();
        let i = s.find(['=', ' ', '\t', '\r', '\n']).unwrap_or(s.len());
        let key = &s[..i];
        s = s[i..].trim_start();
        let Some(rest) = s.strip_prefix('=') else {
            continue;
        };
        s = rest.trim_start();
        let value;
        if let Some(q @ ('\'' | '"')) = s.chars().next() {
            (value, s) = s[1..].split_once(q)?;
        } else {
            let n = s.find(char::is_whitespace).unwrap_or(s.len());
            (value, s) = s.split_at(n);
        }
        if key.eq_ignore_ascii_case(field) {
            return Some(decode(value));
        }
    }
    None
}
fn emit(items: &mut Vec<Item>, buf: &mut String, link: &mut Option<Url>) {
    let text = decode(buf);
    buf.clear();
    if let Some(url) = link.take() {
        items.push(Item::Link(
            if text.is_empty() {
                url.to_string()
            } else {
                text.chars().take(160).collect()
            },
            url.into(),
        ));
    } else if !text.is_empty() {
        let mut chars = text.chars().peekable();
        while chars.peek().is_some() && items.len() < 1200 {
            items.push(Item::Text(chars.by_ref().take(240).collect()))
        }
    }
}
fn parse(input: &str, base: &Url, html: bool) -> Vec<Item> {
    let mut items = vec![];
    let mut buf = String::new();
    let mut link = None;
    let mut skip = String::new();
    let mut s = input;
    if html {
        while let Some((text, after)) = s.split_once('<') {
            if items.len() >= 1200 {
                items.push(Item::Text("已达到页面条目上限".into()));
                return items;
            }
            if skip.is_empty() {
                buf.push_str(text)
            }
            if let Some(comment) = after.strip_prefix("!--") {
                s = comment.split_once("-->").map_or("", |x| x.1);
                continue;
            }
            let Some((tag, next)) = after.split_once('>') else {
                s = "";
                break;
            };
            s = next;
            let (name, attrs) = tag
                .trim()
                .split_once(char::is_whitespace)
                .unwrap_or((tag.trim(), ""));
            let name = name.to_ascii_lowercase();
            if !skip.is_empty() {
                if name == skip {
                    skip.clear()
                }
                continue;
            }
            match name.as_str() {
                "script" | "style" | "svg" | "template" => skip = format!("/{name}"),
                "include-fragment" if base.host_str() == Some("github.com") => {
                    if let Some(url) = attribute(attrs, "src")
                        .and_then(|s| base.join(&s).ok())
                        .and_then(|u| checked(u).ok())
                        .filter(|u| {
                            u.host_str() == Some("github.com")
                                && u.path().contains("/releases/expanded_assets/")
                        })
                    {
                        emit(&mut items, &mut buf, &mut link);
                        items.push(Item::Link("展开发布附件".into(), url.into()));
                    }
                }
                "a" => {
                    emit(&mut items, &mut buf, &mut link);
                    link = attribute(attrs, "href")
                        .filter(|h| !h.is_empty() && !h.starts_with('#') && h.len() <= 4096)
                        .and_then(|h| base.join(&h).ok())
                        .and_then(|u| checked(u).ok());
                }
                "/a" => emit(&mut items, &mut buf, &mut link),
                "br" | "hr" | "li" | "p" | "div" | "/p" | "/div" | "/title" | "/h1" | "/h2"
                | "/h3" | "/tr"
                    if link.is_none() =>
                {
                    emit(&mut items, &mut buf, &mut link)
                }
                _ => buf.push(' '),
            }
        }
    }
    if skip.is_empty() {
        buf.push_str(s)
    }
    emit(&mut items, &mut buf, &mut link);
    items
}
fn filename(raw: &str) -> Option<String> {
    let name = raw.trim().trim_matches('"');
    let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
    if !matches!(
        ext.as_str(),
        "zip" | "img" | "bin" | "xz" | "gz" | "7z" | "zst" | "tar" | "tgz" | "rar" | "lz4"
    ) || name.starts_with('.')
        || name.len() > 180
        || name.contains(['/', '\\'])
    {
        return None;
    }
    Some(
        name.chars()
            .map(|c| {
                if c.is_alphanumeric() || ".-_+".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .collect(),
    )
}
pub fn request(
    servers: Servers,
    input: &str,
    save: Option<FileOffer>,
    progress: &Progress,
) -> Result<Output> {
    let input = input.trim();
    ensure!(
        !input.is_empty() && input.len() <= 4096 && !input.starts_with('/'),
        "请输入 HTTPS 网址"
    );
    let mut url = checked(if input.contains("://") {
        Url::parse(input)?
    } else {
        Url::parse(&format!("https://{input}"))?
    })?;
    let agent = configured(servers, true);
    for _ in 0..9 {
        ensure!(!progress.cancel.load(Relaxed), "已取消");
        let mut r = agent
            .get(url.as_str())
            .header("User-Agent", "Skyward/0.7")
            .header("Accept-Encoding", "identity")
            .call()?;
        let header = |key: &str| {
            r.headers()
                .get(key)
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
        };
        if r.status().is_redirection() {
            ensure!(
                save.is_none() && !header("location").is_empty(),
                "下载地址已变化，请重新打开"
            );
            url = checked(url.join(header("location"))?)?;
            continue;
        }
        ensure!(r.status().as_u16() == 200, "HTTP {}", r.status());
        ensure!(
            matches!(header("content-encoding"), "" | "identity"),
            "不支持该传输编码"
        );
        let mime = header("content-type")
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let len = header("content-length").parse::<u64>().ok();
        let name = header("content-disposition")
            .split(';')
            .filter_map(|x| x.trim().split_once('='))
            .find(|(k, _)| k.eq_ignore_ascii_case("filename"))
            .and_then(|(_, v)| filename(v))
            .or_else(|| filename(url.path().rsplit('/').next()?));
        let html = matches!(mime.as_str(), "text/html" | "application/xhtml+xml");
        if !html
            && !mime.starts_with("text/")
            && let Some(name) = name
        {
            let offer = FileOffer {
                url: url.into(),
                name,
                bytes: len,
            };
            if let Some(expected) = save {
                ensure!(expected == offer, "文件信息已变化，请重新确认");
                let root = Path::new("/sdcard");
                ensure!(
                    skyward_block::mount::is_mount_point(root)?
                        && skyward_block::mount::is_mount_point(Path::new("/data"))?,
                    "请先到「解密」打开内部存储"
                );
                let dir = root.join("Download");
                if !dir.try_exists()? {
                    fs::create_dir(&dir)?;
                }
                ensure!(dir.symlink_metadata()?.is_dir(), "Download 必须为真实目录");
                let mut body = r.body_mut().with_config().limit(u64::MAX).reader();
                return store(&dir, &offer, &mut body, progress).map(Output::Saved);
            }
            return Ok(Output::Offer(offer));
        }
        ensure!(
            save.is_none() && (html || mime == "text/plain" || mime == "text/markdown"),
            "不支持此内容类型或文件名"
        );
        let mut data = Vec::new();
        r.body_mut()
            .as_reader()
            .take(2097153)
            .read_to_end(&mut data)?;
        ensure!(data.len() <= 2097152, "网页超过 2 MiB");
        let items = parse(&String::from_utf8_lossy(&data), &url, html);
        return Ok(Output::Page(url.into(), items));
    }
    bail!("重定向过多")
}

fn store(dir: &Path, offer: &FileOffer, body: &mut impl Read, p: &Progress) -> Result<String> {
    use std::os::unix::{fs::OpenOptionsExt, io::AsRawFd};
    let handle = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(dir)?;
    let fd = handle.as_raw_fd();
    let pinned = std::path::PathBuf::from(format!("/proc/self/fd/{fd}"));
    ensure!(!pinned.join(&offer.name).try_exists()?, "同名文件已存在");
    let tmp = format!(".{}.part", offer.name);
    let path = pinned.join(&tmp);
    let available = || -> Result<u64> {
        let mut stat = std::mem::MaybeUninit::<libc::statvfs>::uninit();
        // SAFETY: handle stays open; only read a successful result.
        if unsafe { libc::fstatvfs(fd, stat.as_mut_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let stat = unsafe { stat.assume_init() };
        Ok((stat.f_bavail as u64)
            .saturating_mul(stat.f_frsize as u64)
            .saturating_sub(128 << 20))
    };
    let limit = available()?;
    ensure!(
        offer.bytes.unwrap_or(0) <= limit,
        "空间不足，需保留 128 MiB"
    );
    let mut file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .mode(0o644)
        .open(&path)?;
    let result = (|| {
        let mut buf = vec![0; 256 * 1024];
        let mut hash = Sha256::new();
        let mut total = 0u64;
        loop {
            ensure!(!p.cancel.load(Relaxed), "已取消");
            let n = body.read(&mut buf)?;
            if n == 0 {
                break;
            }
            total += n as u64;
            ensure!(
                total <= limit && (total % (16 << 20) >= n as u64 || available()? >= n as u64),
                "存储空间不足"
            );
            file.write_all(&buf[..n])?;
            hash.update(&buf[..n]);
            p.bytes.store(total, Relaxed);
        }
        ensure!(
            total > 0 && offer.bytes.is_none_or(|n| n == total),
            "文件长度不匹配"
        );
        file.sync_all()?;
        ensure!(!p.cancel.load(Relaxed), "已取消");
        let a = std::ffi::CString::new(tmp)?;
        let b = std::ffi::CString::new(offer.name.as_str())?;
        // SAFETY: both names are single components relative to the pinned directory.
        if unsafe { libc::syscall(libc::SYS_renameat2, fd, a.as_ptr(), fd, b.as_ptr(), 1u32) } != 0
        {
            let error = std::io::Error::last_os_error();
            if error.kind() != std::io::ErrorKind::PermissionDenied {
                return Err(error.into());
            }
            // DBY permits creation and deletion in shared storage but denies
            // rename and link. Only publish a fully received, synced payload.
            use std::io::Seek;
            ensure!(available()? >= total, "保存需要额外的文件副本空间");
            file.rewind()?;
            let target = pinned.join(&offer.name);
            let mut dest = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o644)
                .open(&target)?;
            let copy = (|| -> Result<()> {
                let mut check = Sha256::new();
                let mut left = total;
                while left > 0 {
                    ensure!(!p.cancel.load(Relaxed), "已取消");
                    let n = left.min(buf.len() as u64) as usize;
                    file.read_exact(&mut buf[..n])?;
                    dest.write_all(&buf[..n])?;
                    check.update(&buf[..n]);
                    left -= n as u64;
                }
                dest.sync_all()?;
                ensure!(check.finalize() == hash.clone().finalize(), "临时文件内容变化");
                ensure!(!p.cancel.load(Relaxed), "已取消");
                Ok(())
            })();
            if let Err(e) = copy {
                let _ = fs::remove_file(&target);
                return Err(e);
            }
            fs::remove_file(&path)?;
        }
        Ok(format!(
            "已保存 /sdcard/Download/{} · {} B · SHA-256 {}",
            offer.name,
            total,
            hex::encode(hash.finalize())
        ))
    })();
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn links() {
        let u = Url::parse("https://example.org/dir/").unwrap();
        let v = parse(
            r#"<style>skip</style><script>evil()</script><p>中文 &amp; text</p><a data-href="bad" href='../a.zip?a=1&amp;b=2'><b>Go</b></a><a href="file:///init">no</a>"#,
            &u,
            true,
        );
        assert_eq!(v[0], Item::Text("中文 & text".into()));
        assert_eq!(
            v[1],
            Item::Link("Go".into(), "https://example.org/a.zip?a=1&b=2".into())
        );
        assert_eq!(v.len(), 3);
        let gh = Url::parse("https://github.com/a/b/releases").unwrap();
        let assets = parse(
            r#"<include-fragment src="/a/b/releases/expanded_assets/v74"></include-fragment>"#,
            &gh,
            true,
        );
        assert!(matches!(&assets[..],[Item::Link(_,u)] if u.ends_with("/v74")));
        for s in ["http://a", "https://name@example.org", "file:///init"] {
            assert!(checked(Url::parse(s).unwrap()).is_err())
        }
        for s in ["../test.img", "/dev/block", "a.sh", ".hidden.zip"] {
            assert!(filename(s).is_none())
        }
    }
    #[test]
    fn download() {
        let dir = std::env::temp_dir().join(format!("sky-browser-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut f = FileOffer {
            name: "test.img".into(),
            bytes: Some(4),
            url: String::new(),
        };
        let p = Progress::default();
        let run = |f: &FileOffer| store(&dir, f, &mut &b"abc"[..], &p);
        assert!(run(&f).is_err());
        f.bytes = Some(3);
        p.cancel.store(true, Relaxed);
        assert!(run(&f).is_err());
        p.cancel.store(false, Relaxed);
        assert!(run(&f).unwrap().contains("ba7816bf"));
        assert!(run(&f).is_err());
        assert_eq!(fs::read(dir.join(&f.name)).unwrap(), b"abc");
        fs::remove_file(dir.join(&f.name)).unwrap();
        fs::remove_dir(dir).unwrap()
    }
}
