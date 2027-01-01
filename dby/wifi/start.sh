#!/system/bin/sh
set -eu
# Skyward keeps the parent private. Socket creation on rootfs is denied.
dir=/skyward/run/supplicant
mkdir -p "$dir"
if ! grep -q " $dir tmpfs " /proc/mounts; then
    mount -t tmpfs -o mode=0700,size=256k,nosuid,nodev,noexec tmpfs "$dir"
fi
if [ -d /sys/class/net/wlan0 ]; then exit 0; fi
if ! grep -q ' /vendor/firmware_mnt ' /proc/mounts; then
    mount -t vfat -o ro,nosuid,nodev,noexec,shortname=lower /dev/block/by-name/modem /vendor/firmware_mnt
fi
setprop odm.erecovery.run.wcnss start
sleep 3
start wifi_driver_init
