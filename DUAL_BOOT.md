# Skyward V77 · DBY-W09 单槽 Android 17 双启动实验版

**实验版，仅适用于匹配下述 ramdisk 的 DBY-W09、crDroid 17 和 LineageOS24 v116。** 未使用 DSU。初始默认启动 crDroid，可在 Recovery 更改。禁止混用旧版安装包、临时诊断镜像和新版选择器。副系统文件不受实体 super 的 AVB 校验保护，请只使用来源可信且摘要一致的镜像。Skyward 以 [kirklin/skyward v0.7.0](https://github.com/kirklin/skyward/tree/5a2e966b7be83ec82bda3d902cd0c0ef1ebc4f1e) 为基础，Recovery 打包沿用 [xixiaobei-bei/skyward-mha](https://github.com/xixiaobei-bei/skyward-mha) 的华为方式。正常启动选择器是独立的 DBY 适配。

公开附件只提供 Recovery 和校验文件。下表中的另外两个文件需要使用自己的原始 ramdisk、签名密钥和对应的 LineageOS 镜像在本地生成。文中的文件位置以本地构建目录 out/v77 为准。

## 从 V76 升级与日常使用

已有 V76 双系统时，保留原来的七个镜像和 ready 文件。不要重装 ZIP。需要分别更新 recovery_ramdisk 和正常启动的 ramdisk。新选择器仍然识别 V76 的安装目录和镜像，旧选择器仅支持 12 GiB Data。改过容量后，回退 V76 之前须先在 V77 调回 12 GiB，确认能够启动，并把默认系统设为 crDroid。

1. 在 Skyward 主页左侧打开「双系统安装与管理」。首次安装点「安装副系统」，在安装页手动选择下表中的 ZIP，核对包名和来源再滑动确认。已有系统请直接选择默认启动项。
2. 点选 crDroid 或 LineageOS 会保存默认值。普通重启和关机再开机沿用它。设置保存在实体 Cache，清除该分区会恢复为 crDroid。使用 LineageOS 时，副系统自己的 Cache 与这里的设置分开。
3. 在「重启」中选择「按默认启动」或「仅本次」的系统，再滑动确认。仅本次的选择不改变默认值。若要取消，滑动前改选默认项或退出重启页面。
4. 在双系统页点「减少 1 GiB」或「增加 1 GiB」，核对当前容量和目标容量，再滑动确认。范围 4–96 GiB，电量至少 35%。仅改变副系统 ext4 镜像，不重新划分实体分区。

### 调整容量之前

请先保存重要文件。主存储可用空间至少要达到新旧容量中较大的一项再加 2 GiB。例如从 12 GiB 缩至 8 GiB，主存储至少要有 14 GiB 空闲。缩容下限由文件系统实际占用及元数据决定，不能只看文件大小。不要同时从电脑操作镜像或启动其他存储任务。

调整时先复制并逐字节比对镜像，使用 Recovery 的 linker64 运行 e2fsck 和 resize2fs，再只读复检，最后在同一目录替换文件。期间不要断电或强制重启。若中断，不要格式化 Data。先检查 data.img 的大小及文件系统，再确认是否有未完成的 .resize77-* 副本。

## 三个文件分别做什么

| 文件 | 用途 |
|---|---|
| DBY76-LineageOS24-v116.zip | 在 Skyward 的「安装」运行。只建立副系统镜像，不会自动修改启动分区。安装包含机主提供的系统，不随开源补丁发布 |
| DBY-W09-Skyward-v0.7.0-MHA-v77-recovery_ramdisk.img | 仅供 recovery_ramdisk，32 MiB。包含主页双系统管理和重启选项 |
| DBY-W09-v77-ramdisk.img | 仅供正常启动的 ramdisk，2 MiB。包含启动选择器和原有 init 链，使用本地开发密钥签名。离线签名通过不能证明设备接受此密钥 |

两种 ramdisk 不可互换。以上均不应写到 boot、recovery、super、vbmeta 或 userdata。正常引导镜像是基于本机现有 ramdisk 生成的专用文件。回退用的原始输入是本目录 source.img，SHA-256 为 79167b7deb8509d6adb75b3f0b5317aab144b87968b9cc4c14e63a20a14f78a6。V75 Recovery 在相邻 v75 目录，SHA-256 为 39cc0bfce3d1000c57280df18742b4d871da7777453704b434af0ed374cdd234。更换正常启动镜像前务必确保可以通过实体键进入引导程序 Fastboot。不要锁回引导程序。

## 安装和选择的设计

1. 使用当前 Skyward 打开内部存储。复制 ZIP 后仍须至少有 17 GiB 可用。使用「安装」选择 ZIP。脚本只接受本机 F2FS 主卷，检查机型及设备节点，并拒绝重用已有 /data/local/skyward76。首次安装若中断，先确认没有安装进程并检查该目录，不要清除主 Data。
2. ZIP 依次保存 system、vendor、odm、hw_product 镜像，逐个核对摘要。在新建的私有目录中预分配并创建 12 GiB 的 ext4 Data、32 MiB 的 Metadata 和 64 MiB 的 Cache。真实主系统仍使用 F2FS。全部成功才写入 ready。副系统的镜像文件存放在主数据分区，清除主 Data 会连同副系统一起删除。
3. 在确认安装结果、Fastboot 可用和有现场协助后，再分别验证 V77 Recovery、配套 ramdisk 和主系统默认启动。没有确认主系统能正常启动之前不要选择副系统。
4. 首次请在「重启」选「仅本次 · LineageOS」，确认正常开机和内部存储可用后再考虑更改默认值。若副系统启动异常，请进 Recovery 将默认值改回 crDroid。
5. 验收时分别核查 /data、/metadata、/cache、/system 和 /vendor 的实际来源、两个独立标记文件、开机完成状态、触控、Wi-Fi、休眠唤醒和能否回到 Skyward。任何异常都不要操作格式化、恢复出厂设置、OTA 或全量刷写 super。

## 内部实现和限制

配置位于实体 /cache/recovery/skyward。default77 选择长期启动 LineageOS，primary77 和 boot76 分别指示一次性启动 crDroid 和 LineageOS。选择器会先消费单次请求。在准备副系统挂载时暂时将 default77 改名为 pending77，映射完成才恢复。交给 Android init 之后发生的失败不能自动检测，遇到反复重启时需用按键回 Recovery 改选 crDroid。只有选择副系统时才检查 sda40、私有目录权限、镜像尺寸、文件系统标识和 vendor 挂载表内容。选择器在内存中切换本机 init.android 的设备树挂载表查询路径，使用专用第一阶段 fstab。这个改动依赖原始 ramdisk 和固定的文件位置，不能直接套用到更新的内核包。

| 镜像 | 底层设备 | Android 访问路径 | 用途 |
|---|---|---|---|
| system.img | loop8 | dm-0 | 只读系统根 |
| vendor.img | loop9 | dm-1 | 只读厂商组件，含配套 fstab.qcom |
| odm.img | loop13 | dm-2 | 只读设备配置 |
| hw_product.img | loop14 | dm-3 | 只读华为产品配置 |
| metadata.img | loop10 | /metadata | 副系统元数据 |
| data.img | loop11 | /data | 第一阶段挂载的独立 ext4 用户卷 |
| cache.img | loop12 | /cache | 第二阶段挂载的独立缓存 |

四个只读线性映射须分别命名为 system、vendor、odm、hw_product，供 vold 按名查找。创建失败或编号不匹配就放弃本次启动，不替换同名设备。主系统继续使用实体 super 和 F2FS 用户卷。不要在副系统里运行更新分区、重建 super、恢复出厂设置或格式化工具。

## 异常恢复

Data 镜像的初始逻辑容量为 12 GiB。文件系统回收未使用的空间后，宿主 F2FS 实际占用可能下降。请在主系统保留足够的空闲空间，避免副系统写入时宿主卷耗尽。两套系统的下载目录相互独立。在 Skyward 中打开主系统内部存储时，看到的是主系统下载目录。

若进入 Fastboot，先用 `fastboot getvar is-userspace` 确认模式。在引导程序 Fastboot 下使用 `fastboot reboot recovery` 返回 Skyward，取消一次性请求后重启系统。若主系统仍无法启动，确认 source.img 的哈希与本页一致，再用 `fastboot flash ramdisk source.img` 恢复本机原始 ramdisk。不要用 recovery_ramdisk 替代它。若已进入 Skyward 但安装提示目录存在，保留该目录，先检查现有镜像和 ready 文件。重装 ZIP 不能用来修复已有的副系统。

宿主 F2FS 为镜像提供空间，不是针对高权限软件的安全沙箱。设备共享内核、固件、persist 和引导状态。需要实机验证启动顺序、环回设备编号、设备节点标签、挂载权限、KernelSU 接管路径、LineageOS 兼容性和共用硬件服务。没有修改 SELinux 强制模式或关闭 AVB。若启动镜像被拒绝，先恢复原 ramdisk，不能假定用一次性标志即可绕过发生在选择器之前的失败。

## 源码与构建

V77 基于 V76 提交 7d3e1bcb7d26be124e8d543893b14153d67d2f1a。安装器按本地指定版本的原始逻辑镜像构建，输入放在 out/v77/compare，包含 system.img、vendor.img、odm.img、hw_product.img、fstab.qcom。禁止使用不匹配的镜像。prepare.py patch 会检查挂载表的摘要和固定偏移，并仅修改输出副本。安装脚本使用设备自带的 mke2fs，仅对新建的普通文件执行。

在仓库根目录先运行 python3 dby/dual/prepare.py patch，再按 build-stage.sh 的参数构建选择器和配套 ramdisk。执行 python3 dby/dual/make_zip.py 生成 ZIP。Recovery 使用原 V75 构建工具链，输出目录换为 out/v77，保留 V71 基底和 V75 的 dby-wpa，再运行 dby/wifi/pack_wifi.py。实际私钥、设备原始 ramdisk、下载的 ROM 均不纳入源码补丁。
