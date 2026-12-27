// SPDX-License-Identifier: AGPL-3.0-or-later
//! File-only DBY archives. Never map a partition or restore owner, xattr or device nodes.
use crate::{
    Item, Manifest, Part,
    store::{Reader, Writer},
};
use anyhow::{Context, Result, ensure};
use skyward_files::{Cancelled, Ownership::Shared, make_file, make_folder, make_folders};
use std::{
    fs,
    io::{self, Read},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
use tar::{Archive, Builder};

fn valid(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path.components().all(|c| matches!(c, Component::Normal(_)))
        && !path.starts_with("Android")
        && !path.starts_with("Skyward")
}

fn active(stop: &AtomicBool) -> Result<()> {
    if stop.load(Ordering::Relaxed) {
        return Err(Cancelled.into());
    }
    Ok(())
}

// Every directory is made beneath a new root. A failed operation cannot
// remove an older backup, even if two attempts have identical timestamps.
fn fresh(parent: &Path, name: &str, run: impl FnOnce(&Path) -> Result<()>) -> Result<PathBuf> {
    let path = make_folder(parent, name, Shared)?;
    if let Err(e) = run(&path) {
        fs::remove_dir_all(&path).context("remove unfinished DBY folder")?;
        return Err(e);
    }
    Ok(path)
}

fn walk(
    root: &Path,
    dir: &Path,
    stop: &AtomicBool,
    visit: &mut impl FnMut(&Path, bool, u64) -> Result<()>,
) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        active(stop)?;
        let path = entry?.path();
        let rel = path.strip_prefix(root)?;
        if !valid(rel) {
            continue;
        }
        let meta = fs::symlink_metadata(&path)?;
        ensure!(
            meta.is_file() || meta.is_dir(),
            "unsupported media entry {}",
            rel.display()
        );
        visit(rel, meta.is_dir(), meta.len())?;
        if meta.is_dir() {
            walk(root, &path, stop, visit)?;
        }
    }
    Ok(())
}

pub fn measure(root: &Path, stop: &AtomicBool) -> Result<u64> {
    let mut size = 0;
    walk(root, root, stop, &mut |_, dir, len| {
        if !dir {
            size += len;
        }
        Ok(())
    })?;
    Ok(size)
}

pub fn save(
    root: &Path,
    into: &Path,
    stamp: &str,
    mut manifest: Manifest,
    compress: bool,
    stop: &AtomicBool,
    progress: &mut dyn FnMut(u64),
) -> Result<PathBuf> {
    ensure!(
        manifest.items.is_empty() && manifest.device == "HWDBY" && manifest.slot.is_empty(),
        "wrong manifest"
    );
    make_folders(into, Shared)?;
    fresh(into, stamp, |folder| {
        let name = if compress {
            "media.tar.lz4"
        } else {
            "media.tar"
        };
        let mut builder = Builder::new(Writer::create(folder, name, compress, Shared));
        builder.follow_symlinks(false);
        let mut done = 0;
        walk(root, root, stop, &mut |rel, dir, len| {
            let path = root.join(rel);
            if dir {
                builder.append_dir(rel, path)?;
            } else {
                builder.append_file(rel, &mut fs::File::open(path)?)?;
                done += len;
                progress(done);
            }
            Ok(())
        })?;
        let stored = builder.into_inner()?.finish()?;
        let item = Item {
            part: Part::Media,
            name: "media".into(),
            stored,
            unread: vec![],
        };
        verify(folder, &item, stop)?;
        manifest.items.push(item);
        manifest.write(folder, Shared)?;
        Ok(())
    })
}

fn verify(folder: &Path, item: &Item, stop: &AtomicBool) -> Result<()> {
    let stored = &item.stored;
    ensure!(
        item.part == Part::Media && item.name == "media" && !stored.files.is_empty(),
        "not a media archive"
    );
    let base = if stored.compressed {
        "media.tar.lz4"
    } else {
        "media.tar"
    };
    for (i, name) in stored.files.iter().enumerate() {
        ensure!(
            name == &format!("{base}.{i:03}") && fs::symlink_metadata(folder.join(name))?.is_file(),
            "bad archive part"
        );
    }
    let mut reader = Reader::open(folder, stored);
    let mut buf = vec![0; 1 << 20];
    while reader.read(&mut buf)? != 0 {
        active(stop)?;
    }
    reader.check(stored)
}

pub fn restore(
    folder: &Path,
    into: &Path,
    name: &str,
    manifest: &Manifest,
    stop: &AtomicBool,
    progress: &mut dyn FnMut(u64),
) -> Result<PathBuf> {
    ensure!(
        manifest.device == "HWDBY"
            && manifest.slot.is_empty()
            && manifest.items.len() == 1
            && manifest.data_key.is_none(),
        "incompatible DBY archive"
    );
    let item = &manifest.items[0];
    verify(folder, item, stop)?;
    active(stop)?;
    make_folders(into, Shared)?;
    fresh(into, name, |target| {
        let mut reader = Reader::open(folder, &item.stored);
        let mut done = 0;
        for entry in Archive::new(&mut reader).entries()? {
            active(stop)?;
            let mut entry = entry?;
            let rel = entry.path()?.into_owned();
            ensure!(valid(&rel), "invalid media path");
            let path = target.join(rel);
            let kind = entry.header().entry_type();
            if kind.is_dir() {
                make_folder(
                    path.parent().context("parent")?,
                    path.file_name()
                        .and_then(|s| s.to_str())
                        .context("directory name")?,
                    Shared,
                )?;
            } else {
                ensure!(kind.is_file(), "unsupported media entry");
                let mut file = make_file(&path, Shared)?;
                done += io::copy(&mut entry, &mut file)?;
                file.sync_all()?;
                progress(done);
            }
        }
        io::copy(&mut reader, &mut io::sink())?;
        reader.check(&item.stored)
    })
}
