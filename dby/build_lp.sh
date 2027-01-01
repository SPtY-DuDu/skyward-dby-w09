#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-or-later
set -euo pipefail
cd "$(dirname "$0")/.."
toolchain="${ANDROID_NDK_HOME:?}/toolchains/llvm/prebuilt/linux-x86_64"
libs="${1:?Provide the directory of liblp.so and libc++.so from the matching Recovery}"
"$toolchain/bin/aarch64-linux-android30-clang++" -std=c++17 -Os -fPIC -shared \
  -D_LIBCPP_DISABLE_VISIBILITY_ANNOTATIONS -fno-exceptions -fno-rtti -nostdlib++ \
  -Wl,-soname,libdb.so -Wl,-z,defs -Wl,--allow-shlib-undefined \
  -L"$libs" dby/dby_lp.cpp -llp -lc++ -o dby/libdbylp.so
