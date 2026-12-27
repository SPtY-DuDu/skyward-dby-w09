// SPDX-License-Identifier: AGPL-3.0-or-later
//! On-device regression check for the Recovery storage meter. Prints no filenames.
#![allow(dead_code)]
#[cfg(target_os = "android")]
#[path = "../src/decrypt.rs"]
mod decrypt;
#[cfg(target_os = "android")]
#[path = "../src/reset.rs"]
mod reset;
#[cfg(target_os = "android")]
#[path = "../src/wipe.rs"]
mod wipe;
#[cfg(target_os = "android")]
fn main() -> anyhow::Result<()> {
    use anyhow::ensure;
    use std::path::Path;
    let root = Path::new("/data");
    ensure!(std::fs::read_to_string("/skyward/dby-ui")?.trim() == "DBY-W09", "DBY only");
    ensure!(skyward_block::mount::is_mount_point(root)?, "open data first");
    let cfg = skyward_config::DeviceConfig::load("/skyward/device.toml")?;
    let meter = wipe::Measurer::start(&cfg.wipe.logs)?;
    let mut total = false;
    let mut later = false;
    loop {
        let finished = meter.ended();
        for event in meter.events() {
            if let wipe::Found::Size(step, bytes) = event {
                println!("{step:?} {bytes}");
                if step == wipe::Step::Data {
                    let space = skyward_block::mount::space(root)?;
                    total = bytes == space.total - space.free;
                }
                later |= matches!(step, wipe::Step::Media | wipe::Step::Storage);
            }
        }
        if finished { break; }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    ensure!(total && later, "expected total and a shared storage measurement");
    Ok(())
}
#[cfg(not(target_os = "android"))]
fn main() { eprintln!("Android Recovery only"); }
