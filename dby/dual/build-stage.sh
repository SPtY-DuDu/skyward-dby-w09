#!/bin/bash
set -eu
: "${AVBTOOL:?Set AVBTOOL to the path to avbtool.py}"
: "${AVB_KEY:?Set AVB_KEY to your local RSA2048 development signing key}"
test -s out/v77/vendor.h
test -s out/v77/source.img
aarch64-linux-gnu-gcc -Iout/v77 -nostdlib -static -Os -s -fno-builtin -fno-stack-protector -fno-asynchronous-unwind-tables -Wall -Wextra -Wl,--build-id=none,-z,max-page-size=4096 dby/dual/stage.c -o out/v77/selector
python3 -B dby/dual/test_stage.py
python3 -B dby/dual/pack.py "$AVBTOOL" "$AVB_KEY"
