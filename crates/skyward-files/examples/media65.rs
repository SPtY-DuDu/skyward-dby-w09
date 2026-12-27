use skyward_files::{Ownership, make_file, make_folder};
use std::{fs, io::Write, path::Path};
fn main() -> anyhow::Result<()> {
    for dir in ["/sdcard", "/sdcard/Download"] {
        let folder = make_folder(
            Path::new(dir),
            &format!(".skyward-test65-{}", std::process::id()),
            Ownership::Shared,
        )?;
        let p = folder.join("sample");
        let mut f = make_file(&p, Ownership::Shared)?;
        f.write_all(b"test")?;
        f.sync_all()?;
        assert_eq!(fs::read(&p)?, b"test");
        println!("{dir} {:?}", f.metadata()?);
        fs::remove_file(&p)?;
        fs::remove_dir(folder)?;
    }
    Ok(())
}
