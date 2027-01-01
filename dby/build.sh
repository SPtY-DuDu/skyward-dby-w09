#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
set -euo pipefail
cd "$(dirname "$0")/.."
: "${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME to the Android NDK root}"
toolchain="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
target=aarch64-linux-android
export CC_aarch64_linux_android="$toolchain/aarch64-linux-android30-clang"
export AR_aarch64_linux_android="$toolchain/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}" CARGO_PROFILE_RELEASE_OPT_LEVEL=s
cargo +1.100.0 build --locked --target "$target" --release -p skyward -p skyward-icu --target-dir target
cp "target/$target/release/skyward" dby/skyward-v71
cp "target/$target/release/libicu.so" dby/libicu.so
unset CARGO_PROFILE_RELEASE_OPT_LEVEL
RUSTFLAGS="-C target-feature=+crt-static" cargo +1.100.0 build -j1 --locked --target "$target" --release -p skyward-system-init --target-dir target/system-init
cp "target/system-init/$target/release/system-init" dby/system-init
