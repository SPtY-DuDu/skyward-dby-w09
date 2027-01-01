# DBY-W09 无线网络实验版

基于公开的 V71。正式版仍使用原配置。实验镜像增加 WLAN 开关和只输出数量的扫描命令。扫描成功不能证明密码认证、DHCP、DNS 或联网成功。当前构建不支持 SAE，不要用 WPA3 专用网络验证。不要在公共日志里记录热点名、硬件地址或密码。

## 工作方式

Skyward 的 WLAN 工作线程首次开启 wlan0 时调用 start.sh。它在私有目录下给控制套接字挂载 256 KiB 的 tmpfs，按需只读挂载 modem 固件分区，通过原厂属性和 wifi_driver_init 启动无线硬件。关开开关时复用已有网卡。驱动及固件挂载会保留到重启。保持 SELinux Enforcing。

无线程序基于 [hostap wpa_supplicant 2.12](https://w1.fi/releases/wpa_supplicant-2.12.tar.gz)。ifindex.c 通过 IPv4 数据报套接字调用 SIOCGIFINDEX，避免本机 glibc 默认使用的本地套接字无法查询网卡编号。控制通道仍是本机 UNIX 套接字。没有启用写回配置，Skyward 的网络设置仅在当前会话有效。联网探测使用 wlan.toml 中的 HTTP 204 地址。

## 本地构建

先按项目文档准备 Android NDK、Rust 工具链和 Python 依赖。另需 Ubuntu 下的 gcc-aarch64-linux-gnu、libc6-dev-arm64-cross、make 和 dpkg-deb。在仓库根目录下将上面的压缩包和 [Debian libnl3](https://deb.debian.org/debian/pool/main/libn/libnl3/) 的两个 arm64 开发包放到 out/wifi，准确文件名及 SHA-256 见 build.sh。另从 [V71 Release](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/tag/v71) 取得原版镜像放到 out。

```bash
bash dby/wifi/build.sh out/wifi out/wifi/dby-wpa
# 先按 dby/build.sh 导出交叉编译器和链接器环境变量
cargo +1.100.0 build --locked -j1 --target aarch64-linux-android --release -p skyward --bin skyward --target-dir target
cp target/aarch64-linux-android/release/skyward out/wifi/skyward-wifi
python3 dby/wifi/pack_wifi.py out/DBY-W09-Skyward-v0.7.0-MHA-v71-recovery_ramdisk.img out/wifi
```

打包器锁定 V71 基底并核验架构、长度和压缩回读。在对外分发实验镜像前，应一并准备静态链接组件的许可证、对应源代码和重新链接材料。

## 使用

只在带有该配置的实验版里使用。打开设置中的 WLAN，等待扫描后在平板上手动选网。关闭开关后可从电脑运行 `adb shell /sbin/recovery dby-wifi-scan`，等待约 10 至 30 秒。该命令不加入网络，结束时关闭网卡。请勿同时操作 WLAN 开关。重启会清空内存配置。
