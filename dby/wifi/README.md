# DBY-W09 V73 无线网络

基于公开的 V71。V73 镜像增加 WLAN 开关和只输出数量的扫描命令。扫描成功不能证明密码认证、DHCP、DNS 或联网成功。WPA3 个人网络使用 SAE，支持传统模式和 H2E。不要在公共日志里记录热点名、硬件地址或密码。

## 工作方式

Skyward 的 WLAN 工作线程首次开启 wlan0 时调用 start.sh。它在私有目录下给控制套接字挂载 256 KiB 的 tmpfs，按需只读挂载 modem 固件分区，通过原厂属性和 wifi_driver_init 启动无线硬件。关开开关时复用已有网卡。驱动及固件挂载会保留到重启。保持 SELinux Enforcing。

无线程序基于 [hostap wpa_supplicant 2.12](https://w1.fi/releases/wpa_supplicant-2.12.tar.gz)。ifindex.c 通过 IPv4 数据报套接字调用 SIOCGIFINDEX，避免本机 glibc 默认使用的本地套接字无法查询网卡编号。控制通道仍是本机 UNIX 套接字。wpa_supplicant 不写回配置，网络记录由 Skyward 单独管理。联网探测使用 wlan.toml 中的 HTTP 204 地址。

## 本地构建

构建 V75 时使用 v75 标签，依赖包沿用 V73，使用仓库中的打包脚本。先按项目文档准备 Android NDK、Rust 工具链和 Python 依赖。另需 Ubuntu 下的 gcc-aarch64-linux-gnu、libc6-dev-arm64-cross、make 和 dpkg-deb。在仓库根目录下将上面的压缩包和 [Debian libnl3](https://deb.debian.org/debian/pool/main/libn/libnl3/) 的两个 arm64 开发包以及 [OpenSSL](https://deb.debian.org/debian/pool/main/o/openssl/) 的 libssl-dev arm64 开发包放到 out/wifi，准确文件名及 SHA-256 见 build.sh。也可以直接解压发布的无线组件源码 ZIP 到 out/wifi。另从 [V71 Release](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/tag/v71) 取得原版镜像放到 out。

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

打包器锁定 V71 基底并核验架构、长度和压缩回读。无线程序静态链接了 OpenSSL、libnl3 和 glibc。发布附件 DBY-W09-v73-wifi-sources.zip 提供对应源码、开发包、许可证及构建脚本。可在本地替换库再重新链接无线程序，自行替换时同步核对并更新构建脚本中的依赖校验值。

## 使用

打开设置中的 WLAN，等待扫描后在平板上手动选网。关闭开关后可从电脑运行 `adb shell /sbin/recovery dby-wifi-scan`，等待约 10 至 30 秒。该命令不加入网络，结束时关闭网卡。请勿同时操作 WLAN 开关。

流量统计使用 /proc/net/dev 的接收和发送字节列。读取失败时只清零速率显示，保留当前地址和网络连接。

## 设置存储

DBY 不向 metadata 增加写权限。启动时按需挂载 cache，读取 /cache/recovery/skyward/settings.json 和 networks.json，随后释放本次挂载。写入时校验设备号、目录类型、所有者及权限，使用 0700 私有目录和 0600 文件，先同步临时文件，再重命名并同步目录。写入避开安装、备份及 Fastbootd 等任务。不可读时跳过保存，避免覆盖原有设置。MTP 仍需手动开启。

无线密码可被 root 读取。不要将 cache 镜像、配置文件或私人日志公开。忘记网络后等几秒让设置写入完成。若需要彻底清除保存记录，还应考虑已有的分区备份。自动连接要求 SSID 字节和安全类型均匹配，避免同名网络降级。
