# SPDX-License-Identifier: AGPL-3.0-or-later
"""Build a DBY Wi-Fi image from the published V71 ramdisk."""
import argparse
import gzip
import hashlib
import io
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
sys.path.insert(0, str(here.parent))
from pack import ELFFile, le, require, sha, u, symbols
from mha import pack_recovery_huawei as mha

parser = argparse.ArgumentParser()
parser.add_argument("v71", type=Path)
parser.add_argument("binaries", type=Path)
args = parser.parse_args()
base = args.v71.read_bytes()
require(sha(base) == "dbf58de771c3f00adf8b2a5081b4608f3e47dcf14763c47b76793c3fbdbaac70", "Expected published V71")
entries = mha.parse_cpio(gzip.decompress(base[2048:2048 + u(base, 16)]))
profile = mha.find(entries, "skyward/device.toml").data
files = {
    "sbin/recovery": (args.binaries / "skyward-wifi").read_bytes(),
    "sbin/dby-wpa": (args.binaries / "dby-wpa").read_bytes(),
    "skyward/wifi-start.sh": (here / "start.sh").read_bytes(),
    "skyward/device.toml": profile + (here / "wlan.toml").read_bytes(),
}
require(b"/skyward/wifi-start.sh" in files["sbin/recovery"], "missing Wi-Fi integration")
require(b"/cache/recovery/skyward" in files["sbin/recovery"], "missing persistent settings")
require(b"sae_pwe=2" in files["sbin/recovery"], "missing SAE configuration")
require(b"sae_password" in files["sbin/dby-wpa"], "missing SAE support")
require(b"DBY: super still busy" in files["sbin/recovery"], "missing super protection")
require(b"DBY: wrong or busy userdata" in files["sbin/recovery"], "missing Data guard")
for name, blob in files.items():
    if name.startswith("sbin/"):
        elf = ELFFile(io.BytesIO(blob))
        require(elf.header.e_machine == "EM_AARCH64", name)
        if name == "sbin/dby-wpa":
            require(not any(s.header.p_type == "PT_INTERP" for s in elf.iter_segments()), "need static WPA")
    mha.replace_or_add(entries, name, 0o755 if name.startswith("sbin/") else 0o644, blob)
ino = max(e.ino for e in entries)
for entry in entries:
    if not entry.ino:
        ino += 1
        entry.ino = ino
cpio = mha.write_cpio(entries)
payload = gzip.compress(cpio, compresslevel=9, mtime=0)
head = bytearray(base[:2048])
head[16:20] = le(len(payload))
head[576:608] = hashlib.sha1(le(0) + payload + le(len(payload)) + le(0)).digest().ljust(32, b"\0")
require(len(payload) + len(head) <= len(base), "recovery_ramdisk overflow")
image = (bytes(head) + payload).ljust(len(base), b"\0")
decoded = gzip.decompress(image[2048:2048 + u(image, 16)])
require(decoded == cpio, "gzip roundtrip")
table = {e.name: (0, 0, 0, e.data) for e in mha.parse_cpio(decoded)}
for name, blob in files.items():
    require(table[name][3] == blob, name)
table["skyward/skyward"] = table["sbin/recovery"]
symbols(table)
out = args.binaries / "DBY-W09-Skyward-v0.7.0-MHA-v74-recovery_ramdisk.img"
out.write_bytes(image)
require(sha(out.read_bytes()) == sha(image), "image readback")
print(out, sha(image), "free:", len(base) - len(payload) - len(head))
