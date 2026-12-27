// SPDX-License-Identifier: AGPL-3.0-or-later
use skyward_backup::{FORMAT, Manifest, dby};
use skyward_files::{Ownership::Shared, make_file, make_folder};
use std::{fs, io::Write, path::Path, sync::atomic::AtomicBool};
fn main() -> anyhow::Result<()> {
    let root = make_folder(
        Path::new("/sdcard"),
        &format!(".dby-probe-{}", std::process::id()),
        Shared,
    )?;
    let stop = AtomicBool::new(false);
    let result = (|| -> anyhow::Result<()> {
        let dir = make_folder(&root, "Download", Shared)?;
        let src = dir.join("sample.txt");
        let bytes = b"Skyward backup 65".repeat(8192);
        make_file(&src, Shared)?.write_all(&bytes)?;
        let into = root.join("Skyward/backups");
        for compress in [false, true] {
            let stamp = if compress { "packed" } else { "raw" };
            let manifest = Manifest {
                format: FORMAT,
                device: "HWDBY".into(),
                made: 1,
                slot: String::new(),
                system: None,
                android: None,
                data_key: None,
                name: None,
                note: None,
                items: vec![],
            };
            anyhow::ensure!(dby::measure(&root, &stop)? == bytes.len() as u64);
            let folder = dby::save(
                &root,
                &into,
                stamp,
                manifest.clone(),
                compress,
                &stop,
                &mut |_| {},
            )?;
            anyhow::ensure!(
                dby::save(&root, &into, stamp, manifest, compress, &stop, &mut |_| {}).is_err()
            );
            let m = Manifest::read(&folder)?;
            let dest = root.join("Skyward/Restored");
            let restore = || dby::restore(&folder, &dest, stamp, &m, &stop, &mut |_| {});
            let output = restore()?;
            anyhow::ensure!(restore().is_err());
            anyhow::ensure!(fs::read(output.join("Download/sample.txt"))? == bytes);
            let file = folder.join(&m.items[0].stored.files[0]);
            fs::OpenOptions::new()
                .write(true)
                .open(file)?
                .write_all(b"INVALID!")?;
            anyhow::ensure!(
                dby::restore(&folder, &dest, "bad", &m, &stop, &mut |_| {}).is_err()
                    && !dest.join("bad").exists()
            );
            println!("{stamp} round trip, collision and corruption OK");
        }
        Ok(())
    })();
    fs::remove_dir_all(root)?;
    result
}
