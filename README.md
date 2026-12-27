# Skyward V63 · 华为 MatePad 11（DBY-W09）

基于 [kirklin/skyward v0.6.1](https://github.com/kirklin/skyward/tree/v0.6.1)，移植方法参考 **[xixiaobei-bei 的华为 Mate 9 方案](https://github.com/xixiaobei-bei/skyward-mha/blob/main/PORTING.md)**。V63 是本机适配迭代号。这里提供源码、设备配置和离线打包工具。

> **实验版，仅适用于 DBY-W09。早期版本在 HarmonyOS 4.2.0.208 上人工验证过横屏、触控与设置中的振动。V63 验证范围见下文。** 刷包、格式化、解密、备份恢复及其他机型均未验证。界面仍有写入功能。没有提供可直接刷入的镜像。

[制作过程、编译与校验](PORTING.md) · [设备配置](devices/dby-w09-42.toml) · [V38 离线报告](dby/verify-v38.json) · [许可证](LICENSE)

## V63 · AOSP 17 读写与系统重启

- 仅针对下文 V62 验证过的 DBY-W09 AOSP 17 F2FS 配置，按需读写挂载 `/data`，保留 nosuid、nodev、noexec 和 noatime。使用默认写入屏障，不自动修复或格式化。此改动不支持鸿蒙加密存储。
- 挂载后按同一文件系统的块数和空闲块计算已用、总量，界面使用十进制 GB。设备规格仍显示标称容量。清理页面遇到禁止访问的分类时跳过该项，继续统计其他分类。没有放宽目录权限。
- 在 DBY 界面明确选择「重启到系统」时，额外处理只有 `--sideload` 的标准 Recovery 启动请求。其他参数、非空保留字段、更新及擦除指令不会被此规则清除。

**验证范围**　DBY-W09 的 V63 实机分区回读与本地镜像一致。使用主程序的 data 命令挂载后，临时文件跨两个路径写入、读回和清理通过。设备信息的总量和空闲字节数与 statvfs 相符。分类测试在更新目录权限受限时仍返回媒体大小。通过 adb reboot sideload 复现原启动记录后，在 Recovery 用临时测试程序执行与菜单相同的系统重启函数，AOSP 17 正常启动。未人工逐项核对 V63 画面。

## V62 · AOSP 17 内部存储

DBY-W09 实机使用 AOSP 17（系统内核 6.18.33，Recovery 内核 4.19.157）。按需打开内部存储时，识别该版本 vendor 中直接指向 /dev/block/by-name/userdata 的 F2FS 配置，使用 ro,norecovery,nosuid,nodev,noexec,noatime 挂载 /data，并将 /data/media/0 绑定到 /sdcard。主页启动时不主动挂载。实机刷入后已验证目录浏览。

仅支持上述配置的只读访问。没有格式化、修复、改写用户分区或提供鸿蒙解密功能。/data/ota_package 的访问权限可能影响容量统计。当前 AOSP 没有 cust 映射，Fastbootd 交接允许其缺省，尚未在此 AOSP 上复测 Fastbootd。

## V61 重启菜单和 Fastbootd

在此前的鸿蒙布局上，V61 的 Fastbootd 已通过 super、system、vendor、odm、hw_product、cust 容量查询。可使用 [查询脚本](dby/check_fastbootd.py) 复核这套五分区布局。recovery_ramdisk 在 Fastbootd 中无法打开，实际刷入使用 Bootloader Fastboot。没有测试通过 Fastbootd 写入分区。


DBY-W09 的重启菜单已移除 EDL。保留系统、Recovery、Fastbootd、Bootloader 和关机。V60.1 和 V60 的记录仅描述当时测试的版本。

进入 Fastbootd 前，检查五个逻辑设备是否均为未挂载、只读、直接映射到 super 的线性设备。检查通过才解除这些临时映射，供 Fastbootd 独占使用。不强制卸载、不改写分区表。选择返回 Recovery 会重启一次，由 init 按当前 super 重新创建映射。若交接中断，请重启回 Recovery 恢复映射。

## V60.1 重启与 Fastbootd

- DBY 启动时只接收单独的 `recovery\n--fastboot\n` 请求。保留混合参数、更新和擦除请求。系统重启额外识别实测的空请求尾部残留，V60 通过重启到鸿蒙测试。V60 起启动时尝试把已挂载的 /metadata 恢复只读。
- V60.1 使用可读的 Android USB 状态节点。端口状态读取失败不会中止页面初始化。返回 Recovery 时跳过 A/B 槽位准备。实机确认 Fastbootd 专页显示、`is-userspace=yes`，返回主页后 fastbootd 停止且 ADB 恢复，/metadata 只读。
- 仅验证模式切换。Fastbootd 可识别 system 为逻辑分区，但查询其容量失败。V60 中 super 与 recovery_ramdisk 容量查询也失败，电脑端 reboot-recovery 命令不受支持。请用页面的「进入 Recovery」返回。未验证写入。
- V60 菜单和 ADB 请求 EDL 都返回了 Recovery，未发现新的 9008 端口。V60.1 没有更改 EDL 路径。

## V59 实机测试

DBY 的设置与无线网络变更只在本次会话生效。V58 实机启动时创建 /metadata/skyward 被拒绝，因此跳过自动保存，不放宽权限。界面重启时跳过面板深度休眠，显示模式、黑帧、唤醒和单个分区的读取错误记录在 /skyward/run/recovery.log。

测试设备使用 4.2 底包与 4.3 super。写入 recovery_ramdisk 后直接启动 Recovery，分区和 /sbin/recovery 的 SHA-256 均与本地构建一致。ADB 可用，日志显示 2560×1600 横屏、60 Hz，aptouch 运行中。启动日志中未再出现自动保存失败。开机约 124 秒后记录到黑帧，背光降至 0，Recovery 和触控服务仍在运行。实际画面、手指触控与息屏后唤醒未人工确认。

[挂载测试程序](crates/skyward-block/examples/dby_mount_test.rs) 使用独立挂载空间和临时 /mnt，调用与界面相同的挂载代码。system、vendor、odm、hw_product、cust 均通过 EROFS 挂载、ro/nodev/nosuid/noexec 标志检查和卸载。测试结束后主挂载空间没有残留。

**已知限制**　V59 跳过自动保存后，启动时已挂载的 /metadata 仍为可写。本次测试手动重新挂为只读并核对了挂载表。此调整只在当前会话生效，镜像尚未自动处理。

## V58 挂载页修复

实机已确认 V58 分区和程序回读一致、触控服务运行。通过独立挂载空间对下列五个分区进行了只读挂载和卸载测试，未人工确认显示和触摸效果。


单个分区缺失、节点类型错误或挂载点被其他设备占用时，保留分区名并禁用这一行。其他分区可以继续操作。界面也会忽略不可用行、超出范围的行和正在使用的分区发出的切换请求。详细原因记录在 Recovery 运行日志中。

## V57 公开源码版

- V39 修正息屏后只有背光的问题。DBY 保留 60 Hz 扫描，息屏时显示黑帧并关闭背光，可能增加待机耗电。挂载页直接读取 system、vendor、odm、hw_product、cust 五个无槽位的映射设备，只读挂载至 /mnt/dby-*。唤醒和 system 开关已在开发机上试过。
- V41 至 V50 在两处部署进程分组配置，指定 recovery 的 VNDK 30。
- V57 仅在界面选择重启到系统时，确认 misc 前 2048 字节只有 boot-recovery 和零填充才清掉这 13 字节。保留带参数的更新、擦除和救援请求。不能修复刷错的 super。
- 公开构建移除了开发镜像的启动挂载探针，和实机 V57 镜像不逐字节相同。只做离线校验，未实机启动此构建。鸿蒙 4.3 内部存储解密不受支持。

## 代码来源与改动范围

| 来源 | 本项目如何使用 |
| --- | --- |
| [kirklin 和 Skyward 贡献者](https://github.com/kirklin/skyward/tree/fdabdfe6ff9844f93cf4c0b193b1e454d8dbd745) | Rust 工作区、Recovery UI、工具及基础设备框架。首个提交保留编译所需源码，省略上游设备测试数据集 described、预览用 MiSans、幻灯片和 CI。完整上游测试需从同一版本补齐资源。 |
| [xixiaobei-bei/skyward-mha](https://github.com/xixiaobei-bei/skyward-mha) | [华为打包脚本](https://github.com/xixiaobei-bei/skyward-mha/blob/3d74ada222bdd72a9a080403dd92e7de2e2bc8e4/tools/pack_recovery_huawei.py) 原样收录于 [dby/mha](dby/mha/pack_recovery_huawei.py)，调用其 CPIO 读写、文件替换、命令链接等函数。移植了 [framebuffer 实现](https://github.com/xixiaobei-bei/skyward-mha/blob/3d74ada222bdd72a9a080403dd92e7de2e2bc8e4/crates/skyward-ui/src/surface.rs)，参考其 UI 后端选择与移除 TWRP 界面的做法。 |
| [Winkmoon](https://github.com/Winkmoon) | Mate 9 作者在 PORTING.md 中注明其上游分支来自 Winkmoon。DBY 代码直接以 kirklin 的 v0.6.1 为基线。 |
| DBY-W09 适配 | 高通 DRM 60 Hz、USB 向右横屏、Protocol A 输入转换、首帧后重启触控服务、振动节点、4.2 原厂头与本机 ramdisk 组合。未使用 Mate 9 镜像或麒麟设备配置。 |

沿用上游 AGPL-3.0-or-later，KirkMono 保留 [OFL 声明](resources/fonts/KirkMono-OFL.txt)。厂商固件、原 Recovery、文泉驿字体和设备日志均需留在本地。原机 TWRP 底包作者尚未核实，以下文指纹为准。

## 已知限制

- 启动后触控需要短暂初始化。设置中的振动强度滑块有反馈，普通点击没有逐次振动。
- ADB 偶尔断开，实测无法写入 `/metadata/skyward`。MTP 默认关闭。
- 曾出现重启又进入 Recovery 的情况，当时也存在误刷 super 的情况，无法归因于单一因素。V38 直接启动 UI，跳过默认 BCB 处理路径。不要假定系统重启、OTA 或救援命令都已验证，也不要盲目清空 misc。
