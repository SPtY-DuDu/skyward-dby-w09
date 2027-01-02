#!/system/bin/sh
# DBY76 payload installer. No device node may ever be a format target.
set -eu
umask 077
Z=$3
OUT=/proc/self/fd/$2
say() {
  echo "ui_print $*" > "$OUT"
  echo "ui_print" > "$OUT"
}
stop() { say "DBY76: $*"; exit 1; }
[ "$(cat /skyward/dby-ui)" = DBY-W09 ] || stop "Wrong device"
[ "$(readlink -f /dev/block/by-name/userdata)" = /dev/block/sda40 ] || stop "Wrong userdata"
grep -Eq '^/dev/block/(sda40|by-name/userdata) /data f2fs rw,' /proc/mounts || stop "Open internal storage first"
[ "$(readlink -f /data/local)" = /data/local ] && [ "$(stat -c '%u:%a' /data/local)" = 0:751 ] || stop "Unsafe parent directory"
D=/data/local/skyward76
[ ! -e "$D" ] && [ ! -L "$D" ] || stop "Directory already exists. Nothing overwritten"
# Require 17 GiB free after the ZIP is already on disk.
avail=$(stat -f -c '%a' /data)
unit=$(stat -f -c '%S' /data)
[ "$unit" = 4096 ] && [ "$avail" -ge 4456448 ] || stop "Need 17 GiB free"
mkdir -m 700 "$D" || stop "Cannot create private image directory"
cd "$D"
[ "$(stat -c '%u:%a' .)" = '0:700' ] || stop "Private directory required"
regular() {
  [ ! -L "$1" ] && [ -f "$1" ] && [ "$(stat -c '%u:%h:%s' "$1")" = "0:1:$2" ] || stop "Unsafe file or bad size $1"
}
payload() {
  say "Extracting and verifying $1"
  name=$1
  bytes=$2
  hash=$3
  shift 3
  [ ! -e "$name" ] && [ ! -L "$name" ] || stop "Existing file"
  for member in "$@"; do
    unzip -p "$Z" "$member" >> "$name" || stop "Cannot read $member"
  done
  regular "$name" "$bytes"
  h=$(sha256sum "$name")
  [ "${h%% *}" = "$hash" ] || stop "SHA-256 failed $name"
}
@IMAGES@
volume() {
  say "Creating isolated $1"
  case "$1" in data.img|metadata.img|cache.img) ;; *) stop "Unknown target";; esac
  [ ! -e "$1" ] && [ ! -L "$1" ] || stop "Existing volume"
  fallocate -l "$2" "$1" || stop "Allocation failed"
  regular "$1" "$2"
  # Use only a regular file in our new, private working directory.
  /system/bin/mke2fs -t ext4 -F -b 4096 -m 0 -E nodiscard -O "$3" "$1" || stop "Cannot create filesystem"
  regular "$1" "$2"
}
volume metadata.img 33554432 extent
volume cache.img 67108864 extent
volume data.img 12884901888 extent,quota
sync
printf 'DBY76-L24-v116\n' > ready
sync
say "LineageOS installed. Requires matching DBY76 ramdisk. Main system remains selected."
