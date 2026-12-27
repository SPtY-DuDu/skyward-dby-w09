// SPDX-License-Identifier: AGPL-3.0-or-later
//! Exercise the real writer with a disposable regular file, never a device.
use std::{io::Cursor,fs};
fn main() -> anyhow::Result<()> {
    let dir=PathBuf::from("/tmp").join(format!("skyward-img-{}",std::process::id()));
    fs::create_dir(&dir)?;
    let path=dir.join("target");
    let data:Vec<u8>=(0..1048576).map(|n|(n%251) as u8).collect();
    let dev=std::slice::from_ref(&path);
    let result=(|| -> anyhow::Result<()> {
        fs::write(&path,vec![0x55;data.len()+4096])?;
        skyward_install::image::flash(&mut Cursor::new(&data),data.len() as u64,dev,&mut |_,_|{})?;
        let got=fs::read(&path)?;
        anyhow::ensure!(got[..data.len()]==data && got[data.len()..].iter().all(|&b|b==0x55));
        anyhow::ensure!(skyward_install::image::flash(&mut Cursor::new(&data),got.len() as u64+1,dev,&mut |_,_|{}).is_err());
        anyhow::ensure!(fs::read(&path)?==got);
        Ok(())
    })();
    fs::remove_dir_all(&dir)?;
    result?;
    println!("image write, readback and oversize refusal OK");
    Ok(())
}
use std::path::PathBuf;
