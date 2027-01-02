# Only the private, unmounted ext4 file selected by the DBY runtime.
set -eu
umask 077
cd /data/local/skyward76
[ "$(pwd -P)" = /data/local/skyward76 ]
old=$1
new=$2
[ "$old" -ge 4 ] && [ "$old" -le 96 ] && [ "$new" -ge 4 ] && [ "$new" -le 96 ]
[ "$old" != "$new" ]
[ ! -L data.img ] && [ -f data.img ]
original=$(stat -c '%d:%i:%s:%Y:%Z' data.img)
[ "$(stat -c '%u:%h:%s' data.img)" = "0:1:$3" ]
[ "$(stat -f -c %S .)" = 4096 ]
need=$old
if [ "$new" -gt "$old" ]; then need=$new; fi
if [ "$(stat -f -c %a .)" -lt "$(((need+2)*262144))" ]; then echo SPACE; exit 2; fi
# Refuse unexpected loop attachments, including those opened by other tools.
for path in /sys/block/loop*/loop/backing_file; do
    if [ -f "$path" ]; then
        name=$(cat "$path") || exit 3
        case "$name" in *skyward76/data.img*) echo BUSY; exit 3;; esac
    fi
done
tmp=$(mktemp .resize77-XXXXXXXX)
trap 'rm -f "$tmp"' EXIT
cat data.img > "$tmp"
cmp data.img "$tmp"
check() {
    /system/bin/linker64 /system/bin/e2fsck "$1" "$tmp"
}
check -fp || [ "$?" = 1 ]
if [ "$new" -gt "$old" ]; then truncate -s "$4" "$tmp"; fi
/system/bin/linker64 /system/bin/resize2fs "$tmp" "$((new*262144))"
[ "$(stat -c '%u:%h:%s' "$tmp")" = "0:1:$4" ]
check -fn
sync
[ "$(stat -c '%d:%i:%s:%Y:%Z' data.img)" = "$original" ]
mv -f "$tmp" data.img
trap - EXIT
sync
