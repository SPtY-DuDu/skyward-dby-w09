#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
# Input directory contains the pinned upstream tarball and Debian arm64 development packages.
set -euo pipefail
src=$(realpath "${1:?input directory}")
dest=$(realpath -m "${2:?output file}")
here=$(cd "$(dirname "$0")" && pwd)
b=$(mktemp -d)
trap 'rm -rf -- "$b"' EXIT
cd "$src"
sha256sum -c <<'EOF'
90c46b0cd148b8e20c3341876c6bd09b826975575b02f5fe8ffd27d2e6c8211f  libnl-3-dev_3.7.0-0.2+b1_arm64.deb
85522896e781f41a4905a37d4242d71f5941c3746f5e1a3437b523bf8b02010b  libnl-genl-3-dev_3.7.0-0.2+b1_arm64.deb
c6941a83bebd83d2a1cd2db56418062d8f48b3200786aacafa194b75a93a3702  libssl-dev_3.0.20-1~deb12u2_arm64.deb
08e23937e16d0155e55cab2b51f51fbe10d80a1aa91c4e15442645059b737ef6  wpa_supplicant-2.12.tar.gz
EOF
for pkg in libnl-3-dev libnl-genl-3-dev; do
    dpkg-deb -x "${pkg}_3.7.0-0.2+b1_arm64.deb" "$b"
done
dpkg-deb -x "libssl-dev_3.0.20-1~deb12u2_arm64.deb" "$b"
tar -xf wpa_supplicant-2.12.tar.gz -C "$b"
cd "$b/wpa_supplicant-2.12/wpa_supplicant"
aarch64-linux-gnu-gcc -c -Os "$here/ifindex.c" -o "$b/ifindex.o"
cat >.config <<EOF
CONFIG_DRIVER_NL80211=y
CONFIG_LIBNL32=y
CONFIG_CTRL_IFACE=y
CONFIG_TLS=openssl
CONFIG_SAE=y
CONFIG_OWE=y
CONFIG_NO_CONFIG_WRITE=y
CONFIG_NO_STDOUT_DEBUG=y
CONFIG_BACKEND=file
CFLAGS += -I$b/usr/include/libnl3 -I$b/usr/include/aarch64-linux-gnu -I$b/usr/include -Os -ffunction-sections -fdata-sections
LDFLAGS += -static -L$b/usr/lib/aarch64-linux-gnu -L$b/lib/aarch64-linux-gnu -Wl,--gc-sections,--wrap=if_nametoindex $b/ifindex.o
EOF
make -j1 wpa_supplicant CC=aarch64-linux-gnu-gcc PKG_CONFIG=false
aarch64-linux-gnu-strip -o "$dest" wpa_supplicant
