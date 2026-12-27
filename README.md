# Skyward V64 · 华为 MatePad 11（DBY-W09）

基于 [kirklin/skyward v0.6.1](https://github.com/kirklin/skyward/tree/fdabdfe6ff9844f93cf4c0b193b1e454d8dbd745)，华为 Recovery 打包方法参考 [xixiaobei-bei/skyward-mha](https://github.com/xixiaobei-bei/skyward-mha)。V64 是 DBY-W09 的适配版本号。

[下载 V64 镜像](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/download/v64/DBY-W09-Skyward-v0.6.1-MHA-v64-recovery_ramdisk.img) · [SHA-256](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/download/v64/SHA256SUMS) · [全部版本](https://github.com/SPtY-DuDu/skyward-dby-w09/releases) · [编译打包](PORTING.md) · [设备配置](devices/dby-w09-42.toml)

> **实验版，仅适用于 DBY-W09。** 目标分区为 `recovery_ramdisk`，大小 32 MiB。请先核对型号、分区和回退条件。不要写入 boot、recovery_vendor、super 或其他型号的设备。镜像不包含 AOSP、鸿蒙系统或 6.18 内核。

## 功能和限制

| 功能 | 使用方法与边界 |
| --- | --- |
| 显示与触控 | USB 接口向右横屏，2560 × 1600、60 Hz。首帧后触控服务需要短暂初始化。设置里的振动强度滑块可触发振动，普通点击可能没有反馈。 |
| 文件管理 | 进入文件管理后按需挂载内部存储。适配的 AOSP 17 未加密 F2FS 布局支持读写，`/sdcard` 对应 `/data/media/0`。删除和覆盖会直接影响系统中的同一份文件。 |
| 容量 | 存储总量和已用量按文件系统块数计算，界面使用十进制 GB。系统保留空间、单位换算和不可访问的目录会导致分类之和与总量不同。 |
| 挂载 | 支持 system、vendor、odm、hw_product，存在 cust 时额外列出。挂载点为 `/mnt/dby-分区名`。只读挂载 ext4 或 EROFS，ext4 禁用日志回放。未知或冲突的签名会被拒绝。 |
| Fastbootd | 从「重启」进入专页。退出时选「进入 Recovery」，设备会重新启动 Recovery 并重建分区映射。刷 Recovery 本身要用引导程序 Fastboot。 |
| ADB 与 MTP | ADB 可用于维护，请只连接可信电脑。MTP 默认关闭。设置及 WLAN 变更仅在当前会话生效。 |
| 不支持或有风险 | 不支持鸿蒙加密内部存储、EDL 菜单或依赖 A/B 槽位的操作。不要把安装、备份恢复、格式化、OTA 和多系统入口当作兼容性保证。 |

## 安装前准备

1. 在系统设置中核对型号为 **DBY-W09**。同名 MatePad 11 有不同硬件，不能单凭屏幕尺寸判断。
2. 电脑准备 adb、fastboot 和可正常识别平板的驱动。设备应已允许刷写，提前准备与当前底包匹配、可启动的原 Recovery 和重要数据的副本。无法进入引导程序或没有回退镜像时请停止。
3. 从同一个 Release 下载 `.img` 和 `SHA256SUMS`。GitHub 自动生成的 Source code 压缩包只供开发，不能在 Recovery 中刷入。

## 校验与刷入

以下为 PowerShell，命令在镜像所在目录执行。每次检查设备列表只连接一台目标设备。任意命令失败就停止。

```powershell
$img = 'DBY-W09-Skyward-v0.6.1-MHA-v64-recovery_ramdisk.img'
if ((Get-Item -LiteralPath $img).Length -ne 33554432) { throw 'Wrong size' }
if ((Get-FileHash -Algorithm SHA256 -LiteralPath $img).Hash -ne 'e37f21fe92999e0f4540128901d2ea1f254b83c7bf3147faa820df82aea474f9') { throw 'Wrong SHA-256' }
adb devices
adb reboot bootloader
```

等待进入引导程序，再逐项检查。设备列表为空、处于 Fastbootd（is-userspace 为 yes）、目标分区不存在或大小不是 0x2000000 时不要刷。旧引导程序可能不支持 is-userspace，需结合设备屏幕确认模式。

```powershell
fastboot devices
fastboot getvar is-userspace
fastboot getvar partition-size:recovery_ramdisk
```

确认上述条件后，只写以下一个分区。看到发送和写入均成功后再重启。

```powershell
fastboot flash recovery_ramdisk $img
if ($LASTEXITCODE -eq 0) { fastboot reboot recovery }
```

## 使用与排障

- **重启系统**　在 Skyward 主页选择「重启 → 系统」，松开音量键。反复回到 Recovery 时，先核对系统镜像、启动请求和按键状态。不要盲目清空 misc 或格式化 data。
- **内置存储为空**　先进入文件管理，再检查 `adb shell cat /proc/mounts` 中的 /data 与 /sdcard。文件系统能挂载并不代表加密目录可读。不要用清除数据的方式尝试解密。
- **挂载失败**　核对 `adb shell ls /dev/block/mapper`。AOSP 四项布局没有 cust 属正常现象。进 Fastbootd 前先关闭已打开的挂载开关。
- **电脑只有 Fastboot 端口**　Fastbootd 工作时 ADB 会暂时退出。用 `fastboot getvar is-userspace` 检查模式。可运行 `python dby/check_fastbootd.py SERIAL --layout aosp` 只读查询，SERIAL 替换为设备序列号，鸿蒙五分区布局用 `--layout harmony`。
- **回退**　重新进入引导程序 Fastboot 并再次核对分区大小。把下面的文件名换成自己保留的可用镜像。此操作只恢复 Recovery，无法修复其他被改写的分区。

```powershell
fastboot flash recovery_ramdisk .\known-good-recovery_ramdisk.img
if ($LASTEXITCODE -eq 0) { fastboot reboot recovery }
```

## 版本变化

- V64 自动识别 ext4 与 EROFS，适配 AOSP 四分区列表、单槽元数据读取和 A/B 操作提示。
- V62–V63 增加未加密 F2FS 内部存储、容量显示及系统重启请求处理。
- V60–V61 调整 Fastbootd 页面、USB 切换和映射释放，移除 EDL 入口。
- 早期适配过程见 [制作说明](PORTING.md) 与 [历史提交](https://github.com/SPtY-DuDu/skyward-dby-w09/commits/main)。

## 代码来源与改动范围

| 来源 | 本项目如何使用 |
| --- | --- |
| [kirklin 和 Skyward 贡献者](https://github.com/kirklin/skyward/tree/fdabdfe6ff9844f93cf4c0b193b1e454d8dbd745) | Rust 工作区、Recovery UI、工具及基础设备框架。首个提交保留编译所需源码，省略上游设备测试数据集 described、预览用 MiSans、幻灯片和 CI。完整上游测试需从同一版本补齐资源。 |
| [xixiaobei-bei/skyward-mha](https://github.com/xixiaobei-bei/skyward-mha) | [华为打包脚本](https://github.com/xixiaobei-bei/skyward-mha/blob/3d74ada222bdd72a9a080403dd92e7de2e2bc8e4/tools/pack_recovery_huawei.py) 原样收录于 [dby/mha](dby/mha/pack_recovery_huawei.py)，调用其 CPIO 读写、文件替换、命令链接等函数。移植了 [framebuffer 实现](https://github.com/xixiaobei-bei/skyward-mha/blob/3d74ada222bdd72a9a080403dd92e7de2e2bc8e4/crates/skyward-ui/src/surface.rs)，参考其 UI 后端选择与移除 TWRP 界面的做法。 |
| [Winkmoon](https://github.com/Winkmoon) | Mate 9 作者在 PORTING.md 中注明其上游分支来自 Winkmoon。DBY 代码直接以 kirklin 的 v0.6.1 为基线。 |
| DBY-W09 适配 | 高通 DRM 60 Hz、USB 向右横屏、Protocol A 输入转换、首帧后重启触控服务、振动节点、4.2 原厂头与本机 ramdisk 组合。未使用 Mate 9 镜像或麒麟设备配置。 |

项目源码沿用上游 [AGPL-3.0-or-later](LICENSE)。KirkMono 保留 [OFL 声明](resources/fonts/KirkMono-OFL.txt)。成品镜像还包含原 Recovery 的文泉驿字体、厂商库和初始化组件，这些第三方内容各自沿用原有许可。原机 TWRP 底包作者尚未核实，文件指纹见 [构建说明](PORTING.md)。本仓库不提供第三方闭源组件的源码、原始固件包、个人备份或设备日志。

从 V64 起，源码对应版本标签，成品镜像及 SHA256SUMS 随同名 Release 发布。请按版本配套下载。
