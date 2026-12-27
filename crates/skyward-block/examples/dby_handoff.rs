// SPDX-License-Identifier: AGPL-3.0-or-later
#[allow(dead_code)]
#[path = "../../skyward/src/dby_mount.rs"]
mod dby_mount;

fn main() -> anyhow::Result<()> {
    dby_mount::handoff(false)?;
    println!("DBY fastboot preflight OK");
    Ok(())
}
