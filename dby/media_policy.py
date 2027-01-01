# SPDX-License-Identifier: AGPL-3.0-or-later
"""DBY-W09 recovery policy for the pinned 4.2 recovery_vendor image only."""
import gzip
import hashlib
import struct

STOCK = '793395828de2d524e598210b0349889ecd2b4efa02921a8b5b582b87cffcf919'
POLICY = '65deff2fcb1b45881822c4848ee8e5452a46bc8b77f624694fd72bfd01993377'
INIT = '4316f881c3ecdcb52d981df85e34f0a660242f6a5b15bd00b802b1a0fec67d47'


def check(data, expected):
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError('unexpected DBY input or output')


def build(vendor, vendor_hash, parse, init, *, directories=False):
    check(vendor, vendor_hash)
    length, = struct.unpack_from('<I', vendor, 16)
    entries = parse(gzip.decompress(vendor[2048:2048 + length]))
    original, = [e.data for e in entries if e.name.removeprefix('./') == 'sepolicy']
    check(original, STOCK)
    # libsepol resolves these IDs in this exact policy only.
    # allow recovery media_rw_data_file:file setattr;
    key = struct.pack('<HHHHI', 746, 2928, 6, 1, 0x01140f5f)
    if original.count(key) != 1:
        raise ValueError('ambiguous policy entry')
    data = bytearray(original)
    data[original.index(key) + 8] |= 0x20
    policy = bytes(data)
    check(policy, POLICY)
    if directories:
        # allow recovery media_rw_data_file:dir setattr;
        directory = struct.pack('<HHHHI', 746, 2928, 7, 1, 0x3714015f)
        if policy.count(directory) != 1:
            raise ValueError('ambiguous directory policy entry')
        data[policy.index(directory) + 8] |= 0x20
        policy = bytes(data)
        check(policy, '6955cf2e46e7c2bb3139af204fc5cfd253648a7c9bfa3779202c61450617f6e5')

    # recovery_vendor supplies /sepolicy after this ramdisk. Direct only
    # recovery init's monolithic policy path to its own copy. Keep the
    # vendor image, platform init and enforcing mode unchanged.
    check(init, INIT)
    marker = b'/odm/etc/selinux/precompiled_sepolicy\0/sepolicy\0'
    if init.count(marker) != 1:
        raise ValueError('unexpected init policy path')
    changed = init.replace(marker, marker.replace(b'/sepolicy\0', b'/dbysepol\0'))
    if len(changed) != len(init) or changed == init:
        raise ValueError('invalid init path replacement')
    return policy, changed
