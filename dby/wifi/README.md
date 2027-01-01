# DBY-W09 V72 无线网络

基于公开的 V71。V72 镜像增加 WLAN 开关和只输出数量的扫描命令。扫描成功不能证明密码认证、DHCP、DNS 或联网成功。当前构建不支持 SAE，不要用 WPA3 专用网络验证。不要在公共日志里记录热点名、硬件地址或密码。

## 工作方式

Skyward 的 WLAN 工作线程首次开启 wlan0 时调用 start.sh。它在私有目录下给控制套接字挂载 256 KiB 的 tmpfs，按需只读挂载 modem 固件分区，通过原厂属性和 wifi_driver_init 启动无线硬件。关开开关时复用已有网卡。驱动及固件挂载会保留到重启。保持 SELinux Enforcing。

无线程序基于 [hostap wpa_supplicant 2.12](https://w1.fi/releases/wpa_supplicant-2.12.tar.gz)。ifindex.c 通过 IPv4 数据报套接字调用 SIOCGIFINDEX，避免本机 glibc 默认使用的本地套接字无法查询网卡编号。控制通道仍是本机 UNIX 套接字。没有启用写回配置，Skyward 的网络设置仅在当前会话有效。联网探测使用 wlan.toml 中的 HTTP 204 地址。

## 本地构建

使用 v72 标签。先按项目文档准备 Android NDK、Rust 工具链和 Python 依赖。另需 Ubuntu 下的 gcc-aarch64-linux-gnu、libc6-dev-arm64-cross、make 和 dpkg-deb。在仓库根目录下将上面的压缩包和 [Debian libnl3](https://deb.debian.org/debian/pool/main/libn/libnl3/) 的两个 arm64 开发包放到 out/wifi，准确文件名及 SHA-256 见 build.sh。也可以直接解压发布的无线组件源码 ZIP 到 out/wifi。另从 [V71 Release](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/tag/v71) 取得原版镜像放到 out。

```bash
bash dby/wifi/build.sh out/wifi out/wifi/dby-wpa
# 预先设置 ANDROID_NDK_HOME
tools="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
export CC_aarch64_linux_android="$tools/aarch64-linux-android30-clang"
export AR_aarch64_linux_android="$tools/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
export CARGO_PROFILE_RELEASE_OPT_LEVEL=s
cargo +1.100.0 build --locked -j1 --target aarch64-linux-android --release -p skyward --bin skyward --target-dir target
cp target/aarch64-linux-android/release/skyward out/wifi/skyward-wifi
python3 dby/wifi/pack_wifi.py out/DBY-W09-Skyward-v0.7.0-MHA-v71-recovery_ramdisk.img out/wifi
```

打包器锁定 V71 基底并核验架构、长度和压缩回读。无线程序静态链接了 libnl3 和 glibc。发布附件 DBY-W09-v72-wifi-sources.zip 提供对应源码、开发包、许可证及构建脚本。可在本地替换库再重新链接无线程序，自行替换时同步核对并更新构建脚本中的依赖校验值。

## 使用

打开设置中的 WLAN，等待扫描后在平板上手动选网。关闭开关后可从电脑运行 `adb shell /sbin/recovery dby-wifi-scan`，等待约 10 至 30 秒。该命令不加入网络，结束时关闭网卡。请勿同时操作 WLAN 开关。重启会清空内存配置。

流量统计使用 /proc/net/dev 的接收和发送字节列。读取失败时只清零速率显示，保留当前地址和网络连接。
