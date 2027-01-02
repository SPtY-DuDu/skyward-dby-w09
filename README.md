# Skyward V77 预发布版 · 华为 MatePad 11（DBY-W09）

基于 [kirklin/skyward v0.7.0](https://github.com/kirklin/skyward/tree/5a2e966b7be83ec82bda3d902cd0c0ef1ebc4f1e)，华为 Recovery 打包方法参考 [xixiaobei-bei/skyward-mha](https://github.com/xixiaobei-bei/skyward-mha)。V77 是 DBY-W09 的适配版本号。

## V77 · 单槽双系统管理（实验性）

[下载 V77 Recovery 和校验文件](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/tag/v77) · [安装条件、构建与回退](DUAL_BOOT.md) · [选择器与安装器源码](dby/dual)

在左侧「双系统安装与管理」安装副系统、设置默认启动项或调整 LineageOS 的独立 Data。初始容量 12 GiB，可按 1 GiB 步长在 4–96 GiB 内调整，受文件系统已用空间和宿主剩余空间限制。「重启」页可以只为本次启动选择 crDroid 17 或 LineageOS 24。共用 6.18 内核，无需 DSU。

**从 V76 升级需同时更新两个 ramdisk。** 已安装的 V76 副系统可以保留，切勿为升级重复安装 ZIP。选择器与安装包须按文档本地构建。清除主 Data 会同时删除副系统。

[上一版 V76](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/tag/v76)

[下载 V75 镜像](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/download/v75/DBY-W09-Skyward-v0.7.0-MHA-v75-recovery_ramdisk.img) · [SHA-256](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/download/v75/SHA256SUMS) · [全部版本](https://github.com/SPtY-DuDu/skyward-dby-w09/releases) · [编译打包](PORTING.md) · [设备配置](devices/dby-w09-42.toml)

> **实验版，仅适用于 DBY-W09。** 目标分区为 `recovery_ramdisk`，大小 32 MiB。请先核对型号、分区和回退条件。不要写入 boot、recovery_vendor、super 或其他型号的设备。镜像不包含 AOSP、鸿蒙系统或 6.18 内核。

## V75 · 网页浏览和下载

在「设置 → WLAN」连接可访问互联网的网络。需要下载时，先从主页进入「解密」，确认文件管理能打开 `/sdcard/Download`。只阅读网页可以跳过这一步。

1. 在「高级 → 网页浏览 · HTTPS」选择「输入网址」，输入域名和路径后按键盘上的「打开」。可以省略 `https://`。也可以直接点 DBY-W09 发布页入口。该入口跟随 GitHub 的 latest 标记，不一定指向编号最大的预发布版。指定版本请直接输入发布页地址，例如 `github.com/SPtY-DuDu/skyward-dby-w09/releases/tag/v74`。
2. 页面显示文字和链接，链接下方显示目标主机。上下滑动查看，每页最多 10 项。点「下一页」继续阅读，点「返回上一个网页」重新请求上一个地址。GitHub 发布页面如果提供附件占位链接，可点「展开发布附件」。
3. 点下载链接后先核对最终来源、文件名和大小。跳转到文件服务器后域名可能变化。点「保存到 /sdcard/Download」才会写入。若下载地址已经失效，回到发布页重新点链接。
4. 等待完成后，将显示的 SHA-256 与发布者在可信渠道给出的值逐位比对。计算摘要不能证明来源或兼容性。确认型号、分区、版本与哈希值后，再自行进入「安装」选择文件。浏览器不会自动安装、解压或写入分区。

### 适用范围和排错

- 只读取 HTTPS 静态 HTML、纯文本和 Markdown 原文。按 UTF-8 读取，不加载图片、样式或 JavaScript，不支持登录、网盘验证码、表单或依赖脚本的下载按钮。单页上限 2 MiB，最多约 1200 项。遇到空白页时可改用发布者提供的 HTTPS 直链。
- 接受服务器以二进制方式返回、文件名以 ZIP、IMG、BIN、XZ、GZ、7Z、ZST、TAR、TGZ、RAR 或 LZ4 结尾的文件。服务端返回 HTML 时按网页显示。链接失效、服务器限制重复请求或要求登录时，下载可能失败。
- 下载按块写入，预留 128 MiB。DBY-W09 的共享存储可能拒绝重命名，此时会先完整接收并同步临时文件，再独占创建目标文件并复制、核对内容。建议准备文件大小两倍以上的空间，另加 128 MiB。完成提示出现前请不要使用目标文件。下载时请勿切换存储、格式化或重启。点「取消请求」后可能需要等待当前网络读取返回。正常取消或失败时删除临时文件。没有断点续传，突然断电可能留下不完整的目标文件，请核对 SHA-256 后再使用。断电还可能留下隐藏的 `.文件名.part`，确认没有任务后再清理。同名文件不会被覆盖。
- 仅在当前进程内保留浏览地址和最近 16 条回退记录。避免在地址中输入密码或私人令牌。请勿将带临时下载参数的链接或截图公开。HTTPS 证书报错时先检查时间及网络连通性。

## V74 · 完整 super 镜像与格式化 Data

**这是预发布版。完整 super 覆盖和真实 userdata 格式化仍需实机验证。** 刷 Recovery 本身只选 recovery_ramdisk。下述 super 操作仅针对另行取得的、与设备及启动组件匹配的完整系统镜像。

- 在「挂载」关闭 system、vendor、odm、hw_product 和 cust，退出会占用这些分区的任务。打开内部存储后进入「安装」，选择完整 super IMG，手动选择 super。核对来源、型号、文件名和分区，确认风险后才可滑动。压缩文件大小不能用于判断能否装下，要看展开后的大小和 LP 布局。
- 只接受已知的 DBY 单设备线性布局。遇到挂载、未知占用或损坏的分区表会拒绝继续。预览不释放映射。滑动确认后释放只读映射，写入并回读，再根据新分区表重建映射。失败时不要直接启动系统。若提示重建映射失败，先重启到 Recovery 重新检查。
- 手动清除全部 Data 时，DBY 的已识别未加密 AOSP 布局只格式化 userdata，创建 F2FS 并保留分区末尾 16 KiB。不会清除 cache、metadata 和 cache 内的无线设置。此路径不适用于加密鸿蒙或保留内部存储的清理方式。
- **格式化会删除内部存储、应用和本机刷机文件。** 在内部存储里的镜像使用完毕前不要格式化。先确认重要文件已另存、MTP 关闭且没有文件占用。更换系统后如分区布局未识别，请勿强制格式化。

## V73 · WLAN 和设置

打开设置里的 WLAN，选择可信的个人网络。支持 WPA2-PSK、WPA3-SAE 及二者的混合模式。纯 WPA3 需要管理帧保护。连接成功后等几秒再重启。保留 WLAN 开关开启，下次正常启动 Recovery 时会优先连接最近使用且安全模式相同的已保存网络。更换路由器安全模式后请手动选择网络。关闭开关可停止自动连接，忘记网络可移除对应记录。

**隐私提示**　设置和网络记录保存在独立 cache 分区的 `/cache/recovery/skyward`。文件仅 root 可读写，密码没有硬件加密。可获得 Recovery root 或读取分区的人也可能读到密码。请只连接可信电脑，转交设备前忘记网络。单独清除 data 不保证清除 cache。清除 cache 会删除已保存的设置和密码。

首次开启要加载原厂固件。网络列表、认证及联网状态是不同阶段。联网状态使用 HTTP 204 探测，拦截探测请求的网络可能显示离线。企业认证与网页认证不在本版适配范围内。不同路由器和原厂无线固件的 WPA3 兼容性可能有差异。

[无线功能原理和编译说明](dby/wifi/README.md) · [无线组件源码、许可证和构建依赖](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/download/v73/DBY-W09-v73-wifi-sources.zip)

## V71 · Fastbootd 逻辑分区刷写

适用于 DBY-W09 当前 AOSP 单槽布局。进入「重启 → Fastbootd」，在电脑上先确认设备和镜像。下面的查询不改分区。

```sh
fastboot getvar is-userspace
fastboot getvar is-logical:vendor
fastboot getvar partition-size:vendor
```

前两项应均为 yes。容量以字节显示，可能是十六进制。只使用与当前系统和机型匹配的镜像。确认目标和文件正确后，可使用标准命令 `fastboot flash vendor vendor.img`。不要用其他系统或不明来源的镜像替换 vendor。空间不足、目标不符或分区表异常时停止操作。完成后选择「进入 Recovery」重建映射。刷 Recovery 本身仍使用引导程序 Fastboot 或 V70 起的本地安装功能。

兼容层保留原有 LP 分配范围及对齐值，不会把物理尾部 168 MiB 纳入可分配空间。等大小且分区表未变时不重写元数据。改变大小仍可能破坏原文件系统。

## V70 单槽 IMG 安装

首次从 V69 或更早版本升级到 V75，请用本文的引导程序 Fastboot 步骤。已经运行 V70 至 V74 时，可直接安装本项目同格式的完整 Recovery 镜像。

1. 从可信 Release 下载镜像，先在电脑比对 SHA-256。把已核对的文件复制到内部存储 Download。关闭 MTP，并确保电量充足。
2. 在「安装」中选择该 IMG，等待读取镜像。列表会显示物理分区和 super 内的逻辑分区。刷本项目时，必须看到 `recovery_ramdisk` 被自动选中，且滑块也写着该名称。若未匹配，请取消。不要选择 `recovery`、`boot` 或 `super`。
3. 核对后滑动确认。写入和回读过程中不要断电。完成后重启到 Recovery，确认版本。若写入报错，请保持当前 Recovery 运行，先检查文件及报错，再决定是否通过引导程序 Fastboot 回退。

### 分区列表与手动刷写

- 每次打开 IMG 都重新扫描内核分区表和 super 元数据，显示分区名、类型和容量。不会把整盘节点当作分区。逻辑分区仅查看。除上述完整 super 映像的专用处理外，已挂载、被其他映射占用、只读或容量不足的物理分区不能选择。
- `recovery_ramdisk` 仅接受符合本设备 4.2 头部布局、内含 HWDBY 配置的完整 32 MiB Skyward 镜像。文件名不能决定目标。
- **手动选择其他物理分区有变砖和丢失数据的风险。** 可选只表示当前设备允许写入且容量足够，不代表镜像适用。核对镜像来源、目标和备份后，勾选带有目标名称的风险提示，再滑动确认。每次换目标都要重新勾选。不要把 Skyward 镜像手动写到其他分区。
- 结构和完整性检查不能验证发布者身份。该限制只适用于原生 IMG 安装，第三方 ZIP 脚本仍可操作其他分区。

## V69 的变化

同步 [Skyward v0.7.0](https://github.com/kirklin/skyward/releases/tag/v0.7.0)。文件管理器可以在部分条目无权访问时继续列出其他文件。新版编辑器增加编码处理、搜索和语法高亮。终端附带精简的 ICU 库，用于识别中文字符宽度和可打印字符。上游还修复了备份中含换行的扩展属性可能导致恢复失败的问题。

保留 DBY 横屏、单槽分区映射、共享存储目录属性权限和手动 MTP 开关。升级 Recovery 不会改变原系统的加密状态。若需要退回旧版，请使用 [V69 对应镜像及校验值](https://github.com/SPtY-DuDu/skyward-dby-w09/releases/tag/v69)，按下文相同方式只写 recovery_ramdisk。

## 功能和限制

| 功能 | 使用方法与边界 |
| --- | --- |
| 显示与触控 | USB 接口向右横屏，2560 × 1600、60 Hz。首帧后触控服务需要短暂初始化。设置里的振动强度滑块可触发振动，普通点击可能没有反馈。 |
| 文件管理 | 从主页进入「解密」挂载内部存储后，再打开文件管理。适配的 AOSP 17 未加密 F2FS 布局支持读写，`/sdcard` 对应 `/data/media/0`。删除和覆盖会直接影响系统中的同一份文件。 |
| 容量 | 存储总量和已用量按文件系统块数计算，界面使用十进制 GB。系统保留空间、单位换算和不可访问的目录会导致分类之和与总量不同。 |
| 挂载 | 支持 system、vendor、odm、hw_product，存在 cust 时额外列出。挂载点为 `/mnt/dby-分区名`。只读挂载 ext4 或 EROFS，ext4 禁用日志回放。未知或冲突的签名会被拒绝。 |
| Fastbootd | 从「重启」进入专页。退出时选「进入 Recovery」，设备会重新启动 Recovery 并重建分区映射。刷 Recovery 本身要用引导程序 Fastboot。 |
| ADB 与 MTP | ADB 可用于维护，请只连接可信电脑。MTP 每次启动仍默认关闭。 |
| 不支持或有风险 | 不支持鸿蒙加密内部存储、EDL 菜单或依赖 A/B 槽位的操作。不要把安装、整机备份恢复、格式化、OTA 和多系统入口当作兼容性保证。 |

## V67 · 共享存储文件时间戳

适用于与本机相同的原厂 4.2 recovery_vendor。刷前可在已运行的 Recovery 中用 `adb shell sha256sum /dev/block/by-name/recovery_vendor` 核对，预期为 `6b3e7ed5c6146496a0d7a2de9182f3731ee4840de579e0e53f29c36426241551`。不匹配时请勿刷入，也不要为匹配本版本而覆盖原厂分区。

修复 Recovery 复制共享存储普通文件时无法设置访问时间和修改时间的问题，包括 Python 的 shutil.copy2。SELinux 强制模式保持开启。新增的 setattr 也允许 Recovery 域对这一类型的普通文件进行权限位和属主等属性操作，仍受其他权限检查约束。V68 起同样适用于共享存储目录，允许复制目录时保留时间和权限位。此变更不保证特定第三方安装包的后续步骤兼容。

## V66 · 文件管理

文件管理默认从根目录 `/` 打开。部分系统链接（例如 `/init`）可以查看名称，但 Recovery 无权读取其目标。V66 保留可见链接并跳过无法读取的条目，其他目录仍可浏览。直接进入受保护目录时可能仍提示权限不足。

要管理个人文件，先从主页进入「解密」等待打开内部存储，再到「文件管理」依次选择 sdcard 和 Download。根目录中的 data、system 等目录属于系统环境，不建议在其中改名、删除或修改权限。

## V65 · 文件传输、侧载与单槽备份

### Windows 文件传输

1. 先在主页打开「解密」并等待内部存储打开。仅打开文件管理可能仍未挂载。使用本机未加密 AOSP 时不需要输入密码。
2. 打开「设置」里的文件传输开关。Windows 在「此电脑」中显示 MatePad 11 和内部存储。没有挂载时可能只看到设备，里面没有存储。
3. 在内部存储根目录或 Download 复制文件。等复制完成再退出，避免同时从 ADB 或本机修改同一文件。MTP 可向可信电脑开放个人文件，用完请关闭。

V65 在新建共享文件时使用内核分配的标签和目录继承的 media_rw 组。新文件权限为 0660，新目录的普通权限为 0770。当系统不允许回填电脑端修改时间时，完整传输的文件保留平板写入时间。无需关闭 SELinux。若目标目录不支持组继承，请先把文件传到内部存储根目录。V64 在创建文件后修改属性可能被系统拒绝，留下的空文件需要从原始文件重新复制。

### ADB 侧载

从 Skyward 进入 ADB 侧载等待页面，运行 `adb devices`。目标应显示为 sideload，这时普通 adb shell 暂时不可用。确认安装包来源、型号与安装要求后才使用 `adb sideload 文件名.zip`。侧载会把包交给安装器，不能用来代替一般文件复制。传输完成只表示设备接收了数据，是否允许安装和最终结果以 Recovery 界面为准。退出后再用 `adb devices` 检查连接。

### ZIP 安装与镜像刷写

- **脚本 ZIP**　在重启前先确认所有要用的文件已有独立副本。关闭挂载页上的逻辑分区开关。仅使用明确适配本机单槽布局的可信安装包，脚本可直接改写分区。通过本地文件或侧载选择后，核对包名和来源再手动确认。开启签名检查时仍需要通过校验。
- **适配范围**　脚本包使用 META-INF/com/google/android/update-binary。DBY 路径不执行 A/B 切槽、自动重刷 Recovery 或静默安装。支持运行脚本不代表支持任意 ROM、增量 OTA 或修改 super 的脚本。
- **裸镜像**　V70 及以上请参阅上方单槽 IMG 安装说明。旧版请用引导程序 Fastboot。

### 备份和恢复

DBY-W09 自 V65 起仅为已挂载的未加密内部存储提供文件级备份，目标为同一台设备的内部存储。无需选择 A/B 槽位。请勿用于鸿蒙加密目录或跨设备迁移。

- **备份**　进入「备份」，选择内部存储，可开启 LZ4 压缩。按时间在 `/sdcard/Skyward/backups/` 创建新目录。每组备份包含 backup.toml 和所有 media.tar 或 media.tar.lz4 分卷。写入后自动读回校验。跳过内部存储顶层的 Android 和 Skyward 目录。遇到不支持的文件类型或无法读取的目录时会报错。
- **另存**　可通过 MTP 将整个时间目录复制到电脑上。保留目录名和全部分卷。备份没有额外加密，请妥善保管。恢复出厂设置、格式化或存储故障都可能同时毁掉本机副本。
- **恢复**　将完整目录放回 backups 下，在恢复页选择对应版本生成的备份。预留解压后的空间。校验通过后提取到 `/sdcard/Skyward/Restored/原备份时间目录/`，不替换正在使用的原文件。需要时再用文件管理器挑选并复制。相同名称的恢复目录已存在时，先将它移到别处。
- **限制**　备份恢复期间暂时撤回 MTP 存储。只恢复目录结构和普通文件内容，不恢复应用私有数据、系统分区、启动分区、基带、权限、时间戳或安全标签。不要导入来源不明的备份，摘要只能检查内容一致性。

## 安装前准备

1. 在系统设置中核对型号为 **DBY-W09**。同名 MatePad 11 有不同硬件，不能单凭屏幕尺寸判断。
2. 电脑准备 adb、fastboot 和可正常识别平板的驱动。设备应已允许刷写，提前准备与当前底包匹配、可启动的原 Recovery 和重要数据的副本。无法进入引导程序或没有回退镜像时请停止。
3. 从同一个 Release 下载 `.img` 和 `SHA256SUMS`。GitHub 自动生成的 Source code 压缩包只供开发，不能在 Recovery 中刷入。

## 校验与刷入

以下为 PowerShell，命令在镜像所在目录执行。每次检查设备列表只连接一台目标设备。任意命令失败就停止。

```powershell
$img = 'DBY-W09-Skyward-v0.7.0-MHA-v75-recovery_ramdisk.img'
if ((Get-Item -LiteralPath $img).Length -ne 33554432) { throw 'Wrong size' }
if ((Get-FileHash -Algorithm SHA256 -LiteralPath $img).Hash -ne 'dbf58de771c3f00adf8b2a5081b4608f3e47dcf14763c47b76793c3fbdbaac70') { throw 'Wrong SHA-256' }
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
- **内置存储为空**　先进入「解密」，再检查 `adb shell cat /proc/mounts` 中的 /data 与 /sdcard。文件系统能挂载并不代表加密目录可读。不要用清除数据的方式尝试解密。
- **挂载失败**　核对 `adb shell ls /dev/block/mapper`。AOSP 四项布局没有 cust 属正常现象。进 Fastbootd 前先关闭已打开的挂载开关。
- **电脑只有 Fastboot 端口**　Fastbootd 工作时 ADB 会暂时退出。用 `fastboot getvar is-userspace` 检查模式。可运行 `python dby/check_fastbootd.py SERIAL --layout aosp` 只读查询，SERIAL 替换为设备序列号，鸿蒙五分区布局用 `--layout harmony`。
- **回退**　重新进入引导程序 Fastboot 并再次核对分区大小。把下面的文件名换成自己保留的可用镜像。此操作只恢复 Recovery，无法修复其他被改写的分区。

```powershell
fastboot flash recovery_ramdisk .\known-good-recovery_ramdisk.img
if ($LASTEXITCODE -eq 0) { fastboot reboot recovery }
```

## 版本变化

- V68 支持共享存储目录属性写入。
- V69 同步 v0.7.0 并加入终端字符宽度支持。
- V70 增加单槽 recovery_ramdisk 镜像安装。
- V75 增加 HTTPS 文字浏览、链接跳转和内部存储下载。
- V74 适配完整 super 镜像和 AOSP F2FS Data 格式化。
- V73 加入 WPA3 个人网络、保存设置和自动连接。
- V72 加入 WLAN，流量统计失败时保持网络连接。
- V71 适配 Fastbootd 逻辑分区容量和对齐。
- V67 支持设置共享存储普通文件的时间戳。
- V66 修复根目录受保护条目导致文件管理无法打开的问题。
- V65 修复 MTP 创建空文件，提供单槽内部存储备份和独立目录恢复。
- V64 自动识别 ext4 与 EROFS，适配 AOSP 四分区列表、单槽元数据读取和 A/B 操作提示。
- V62–V63 增加未加密 F2FS 内部存储、容量显示及系统重启请求处理。
- V60–V61 调整 Fastbootd 页面、USB 切换和映射释放，移除 EDL 入口。
- 早期适配过程见 [制作说明](PORTING.md) 与 [历史提交](https://github.com/SPtY-DuDu/skyward-dby-w09/commits/main)。

## 代码来源与改动范围

| 来源 | 本项目如何使用 |
| --- | --- |
| [kirklin 和 Skyward 贡献者](https://github.com/kirklin/skyward/tree/5a2e966b7be83ec82bda3d902cd0c0ef1ebc4f1e) | Rust 工作区、Recovery UI、工具及基础设备框架。首个提交保留编译所需源码，省略上游设备测试数据集 described、预览用 MiSans、幻灯片和 CI。完整上游测试需从同一版本补齐资源。 |
| [xixiaobei-bei/skyward-mha](https://github.com/xixiaobei-bei/skyward-mha) | [华为打包脚本](https://github.com/xixiaobei-bei/skyward-mha/blob/3d74ada222bdd72a9a080403dd92e7de2e2bc8e4/tools/pack_recovery_huawei.py) 原样收录于 [dby/mha](dby/mha/pack_recovery_huawei.py)，调用其 CPIO 读写、文件替换、命令链接等函数。移植了 [framebuffer 实现](https://github.com/xixiaobei-bei/skyward-mha/blob/3d74ada222bdd72a9a080403dd92e7de2e2bc8e4/crates/skyward-ui/src/surface.rs)，参考其 UI 后端选择与移除 TWRP 界面的做法。 |
| [Winkmoon](https://github.com/Winkmoon) | Mate 9 作者在 PORTING.md 中注明其上游分支来自 Winkmoon。DBY 代码直接以 kirklin 的 v0.7.0 为基线。 |
| DBY-W09 适配 | 高通 DRM 60 Hz、USB 向右横屏、Protocol A 输入转换、首帧后重启触控服务、振动节点、4.2 原厂头与本机 ramdisk 组合。未使用 Mate 9 镜像或麒麟设备配置。 |

项目源码沿用上游 [AGPL-3.0-or-later](LICENSE)。KirkMono 保留 [OFL 声明](resources/fonts/KirkMono-OFL.txt)。成品镜像还包含原 Recovery 的文泉驿字体、厂商库和初始化组件，这些第三方内容各自沿用原有许可。原机 TWRP 底包作者尚未核实，文件指纹见 [构建说明](PORTING.md)。本仓库不提供第三方闭源组件的源码、原始固件包、个人备份或设备日志。

从 V64 起，源码对应版本标签，成品镜像及 SHA256SUMS 随同名 Release 发布。请按版本配套下载。
