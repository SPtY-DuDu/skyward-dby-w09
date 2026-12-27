# DBY-W09 的 V63 构建

按下文相同的工具链和输入准备环境。当前分支的 `bash dby/build.sh` 输出 `dby/skyward-v63` 和 `dby/system-init`。沿用 V57 的打包器，默认读取 V63 程序。选择下列一种底包即可。

```sh
.venv/bin/python dby/pack_v57.py --stock /path/4.2/recovery_ramdisk.img --base /path/v2.img
.venv/bin/python dby/pack_v57.py --stock /path/4.2/recovery_ramdisk.img --base /path/twrp.img --vendor /path/4.2/recovery_vendor.img
```

检查 out/verify-v63.json 和镜像大小。脚本沿用下文的 MHA 打包流程，额外写入 /etc 与 /system/etc 的 cgroups.json、task_profiles.json，初始化 foreground 分组并新建 vendor/build.prop。未包含实验用的开机诊断服务。旧版制作记录和校验值仅适用于 [v38 标签](https://github.com/SPtY-DuDu/skyward-dby-w09/tree/v38)。

## V63 实机核对方法

在 DBY-W09 的 AOSP 17 配置上，打开内部存储后核对 /proc/mounts 中 /data 与 /sdcard 均为 F2FS 且含 rw。用新建的临时文件测试 /sdcard/Download 写入和 /data/media/0/Download 读回，核对后删除。不要改动已有文件。

[分类统计检查程序](crates/skyward/examples/dby_measure.rs) 在 Android 目标上复用清除页面的 Measurer，只读取统计值，不执行清除。配置与主程序相同的 NDK 工具链后，执行 `cargo +1.100.0 build --locked --release --target aarch64-linux-android -p skyward --example dby_measure`，在挂载后的 Recovery 运行。检查总已用字节与 statvfs 一致并且媒体或内部存储分类可用。部分受保护分类可能没有数值，程序不会读取或打印文件内容。

## 离线回归测试

在 Linux 源码根目录运行。挂载页测试需要从相同的 Skyward 上游版本补齐本地预览字体 `resources/fonts/MiSansVF.ttf`，此文件不会打入镜像。测试使用模拟页面和临时文件，不操作真实设备。

```sh
cargo +1.100.0 test --locked -p skyward-sys -p skyward-block -p skyward-info
cargo +1.100.0 test --locked -p skyward-ui fmt::tests
cargo +1.100.0 test --locked -p skyward-ui app::mount::tests
cargo +1.100.0 test --locked -p skyward-ui app::reboot::tests
```

重点检查空的 Recovery 启动请求可以被清除，带参数或保留字段的请求保持原样。挂载页测试覆盖首行不可用时第二行仍指向正确分区，以及对越界点击的处理。测试不验证真实硬件上的分区映射、系统启动或续航。

# DBY-W09 的 V38 制作记录

先读 [来源和限制](README.md)。这里只构建 recovery_ramdisk。主系统、super、内核、recovery_vendor 都不在输出范围内。

## 1. 确认布局和底包

DBY-W09 使用独立的 32 MiB recovery_ramdisk。实机头为 ANDROID! v0，页长 2048，kernel_size 为 0。保留设备自己的内核及启动环境。用 4.2 原厂头保留地址、命令行和版本字段，用户态以本机可启动的 TWRP 环境为基础，保留 init、动态链接器、运行库和触控相关服务。

准备以下本地输入。先用 sha256sum 或 Get-FileHash 比对，文件名相同不代表内容相同。脚本仅接受对应指纹。

| 文件 | SHA-256 |
| --- | --- |
| 4.2 recovery_ramdisk.img | `b2b9e3391927bd31684504e7dee7f527bdcbfe53d4bd325e5d1beeeaada7c3e1` |
| 原机 TWRP recovery_ramdisk | `3033931ea4f2999ecd5a36b19b0100f14c4e0dcde1d0b116bd7cec1778a1d309` |
| 4.2 recovery_vendor.img | `6b3e7ed5c6146496a0d7a2de9182f3731ee4840de579e0e53f29c36426241551` |
| 已做过 V2 的替代输入 | `3fab978d315d2cde3e061b54ca352e6c185e4d3c329b5e6c331e0c606a95dd6a` |

## 2. 从第一版到 V38

1. **V1、V2**。最早用启动选择器和 uinput 转换触摸事件，受权限限制，启动也不稳定。改为由 [dby_touch.rs](crates/skyward/src/dby_touch.rs) 解析 input_mt_wrapper 的 Protocol A 帧。依据 tracking ID 维护触点，处理乱序、抬起和丢帧。保留厂商 aptouch，停止旧 thp_bringup 脚本，从原厂 recovery_vendor 提取 vendor/lib64/libthp_v3.so。提取及哈希检查见 [pack.py](dby/pack.py)。
2. **V3**。采用 xixiaobei-bei 的 MHA 做法清理 CPIO。去掉旧 UI、选择器及多余工具，恢复 init 中的 service recovery /sbin/recovery。安装动态链接的主程序、静态 system-init、配置和字体，重建命令软链接。用 /skyward/dby-ui 标记进入 [main.rs](crates/skyward/src/main.rs) 中的直接 UI 路径。charger 放进独立服务类。
3. **V31–V33**。Recovery 上报范围为 0…1599 和 0…2559，与系统中 0…12799 和 0…20479 不同。[input.rs](crates/skyward/src/input.rs) 处理两种范围。USB 断连后默认停用 MTP。避免写入无权限的 mem_sleep，读取背光节点的亮度上限。
4. **V34**。截图已有主页，面板却只有背光。保留高通 DRM/KMS 优先、fb0 备用的路径，在 [surface.rs](crates/skyward-ui/src/surface.rs) 优先使用 60 Hz。实机从 120 Hz 切换到 60 Hz 后画面可见。
5. **V35、V36**。早期用固定延迟重启 aptouch 再请求 thp_on。随后在 [dby_landscape.rs](crates/skyward/src/dby_landscape.rs) 把 2560×1600 逻辑画面按 32×32 分块旋转到 1600×2560，USB 在右侧。坐标 (x,y) 映射到 (1599−y,x)，归一化触点 (u,v) 逆变换为 (2559v,1599(1−u))。
6. **V37、V38**。启动时主动息屏再唤醒导致黑屏，V38 撤销这一步。[ui.rs](crates/skyward/src/ui.rs) 提交首帧后写 /tmp/dby-frame-ready。打包时注入的 init oneshot 每 200 ms 检查一次，最多 40 次，随后等待 500 ms，重启 aptouch，1 秒后请求 thp_on。该标记只表示程序已提交画面。振动沿用 Haptic 和 Ticks 事件，写入 /sys/class/leds/vibrator 下的 duration 和 activate，以脉冲时长表现强度。

## 3. 编译与单元测试

在 Linux x86_64 或 WSL2 仓库根目录操作。安装 Rustup、Android NDK r27d、Python 3.12 和 venv。下面假设完整 NDK 在 $HOME/android-ndk-r27d。首次构建需要联网获取锁定依赖。

```bash
rustup toolchain install 1.100.0 --profile minimal
rustup target add --toolchain 1.100.0 aarch64-linux-android
export ANDROID_NDK_HOME="$HOME/android-ndk-r27d"
bash dby/build.sh
mkdir -p out
rustc +1.100.0 --edition=2024 --test -O dby/test_touch.rs -o out/test-touch
rustc +1.100.0 --edition=2024 --test -O crates/skyward/src/dby_landscape.rs -o out/test-rotation
out/test-touch && out/test-rotation
python3 -m venv .venv
.venv/bin/python -m pip install pyelftools
```

[构建脚本](dby/build.sh) 使用 NDK 的 API 30 Clang 驱动。实机版使用 WSL2、Clang 14、NDK r27d sysroot 和 llvm-ar，静态 init 链接时指定 Rust 工具链的 rust-lld。主程序使用 release、opt-level=s、两个并行任务。init 单任务构建，启用 +crt-static。工具链和压缩库差异可能改变最终哈希。公开脚本使用完整 NDK，尚未验证干净环境重编译能否逐字节重现。

## 4. 离线组包

把下面路径换成自己的文件。任选一条路径。V2 路径与原制作流程一致。TWRP 路径把 V1、V2 中最终保留的 rc 修改和触控库替换合并到一次操作中，尚未用原始 TWRP 独立复测。

```bash
.venv/bin/python dby/pack_v38.py --stock /path/4.2/recovery_ramdisk.img --base /path/v2.img
# 或者
.venv/bin/python dby/pack_v38.py --stock /path/4.2/recovery_ramdisk.img --base /path/twrp.img --vendor /path/4.2/recovery_vendor.img
```

[打包器](dby/pack_v38.py) 默认从 dby 读取 skyward-v38 和 system-init，可用 --bin-dir 指定其他目录。输入为 LZMA 压缩的 newc，输出为 gzip 级别 7、mtime=0。原 Recovery 的文泉驿字体通过 MiSansVF.ttf 软链接复用，等宽字体来自 KirkMono。脚本更新 ramdisk_size 和旧版 boot ID，补零至分区长度，再解压核对关键文件、链接、ELF 架构、解释器和动态符号。输出只写入 out 目录或 --out 指定的位置，不访问设备。

## 5. 校验与实机结果

执行 `sha256sum out/*.img`。原版记录为 **f262f36fa6119e27bcd151b31a2a4ed478e5beb1563d68a26017c432287c5286**，33,554,432 字节，545 个条目，gzip 为 30,053,832 字节。原 V38 两个程序配合 V2 底包重打包得到同一哈希。对照 [原始报告](dby/verify-v38.json) 中的 program 和 system_init 可区分编译差异与打包差异。boot_verified=false 表示离线打包器没有执行启动验证。

实机当时经 Fastboot 写入 recovery_ramdisk，再重启到 Recovery，经 ADB 回读该分区，SHA-256 一致。观察首帧、aptouch 进程重新启动和 thp_on 请求，再测试返回、设置和振动滑块。触控与横屏的 9 个主机测试通过。上述验证范围不包含实际刷包或数据恢复。若只有背光，先核对显示模式。若触控延迟，检查 /tmp/dby-touch.log 和 init.svc.aptouch。若重复进入 Recovery，先核对启动目标、BCB 与系统分区组合，保留原始状态排查。
