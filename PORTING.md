# DBY-W09 V74 构建与适配指南

V74 以已发布的 V71 为基底。请检出 v74 标签，按 [无线组件构建指南](dby/wifi/README.md) 生成 V74 镜像。以下步骤用于复现 V71 基底及其历史适配。

## V71 基底

仓库提供 DBY-W09 适配源码和打包脚本。只想使用 Recovery 请看 [下载与刷入](README.md)。以下命令在 Linux x86_64 或 WSL2 的仓库根目录执行，生成文件不直接写入平板。

## 1. 准备环境

准备 Git、Python 3.12、venv、Rustup、Android NDK r27d、常用 C/C++ 编译工具和 lz4。首次构建需要联网下载锁定依赖。先解压 NDK，按实际路径设置环境变量。内存较小的设备可保持单任务编译。

```bash
git clone --branch v71 https://github.com/SPtY-DuDu/skyward-dby-w09.git
cd skyward-dby-w09
export ANDROID_NDK_HOME="$HOME/android-ndk-r27d"
export CARGO_BUILD_JOBS=1
rustup toolchain install 1.100.0 --profile minimal
rustup target add --toolchain 1.100.0 aarch64-linux-android
python3 -m venv .venv
.venv/bin/python -m pip install pyelftools
bash dby/build.sh
# 从匹配的 DBY Recovery 提取库，仅用于平台 ABI 链接
mkdir -p "$HOME/dby-input/lp"
adb pull /system/lib64/liblp.so "$HOME/dby-input/lp/"
adb pull /system/lib64/libc++.so "$HOME/dby-input/lp/"
bash dby/build_lp.sh "$HOME/dby-input/lp"
```

构建脚本选择 Android API 30 的 AArch64 Clang 链接器。主程序输出到 `dby/skyward-v71`，静态初始化程序输出到 `dby/system-init`。另有终端使用的精简库 `dby/libicu.so`。三个文件必须由同一份源码生成。打包脚本会在基础镜像没有该库时，将 ARM64 版本放入 `/system/lib64/libicu.so`，仅在 Recovery 运行时使用。不要将它替换到 Android 系统分区。版本号 V71 与上游 v0.7.0 含义不同。

## 2. 准备原料

将有权使用的底包文件放在源码树之外。下文假定目录为 `$HOME/dby-input`。两种路径都需要原厂 recovery_ramdisk 和 recovery_vendor。另选原机 TWRP 或指定的 V2 中间镜像。无需用户数据、完整 9008 备份、super 或独立内核。

| 输入文件 | SHA-256 |
| --- | --- |
| 4.2 recovery_ramdisk.img | `b2b9e3391927bd31684504e7dee7f527bdcbfe53d4bd325e5d1beeeaada7c3e1` |
| 原机 TWRP recovery_ramdisk | `3033931ea4f2999ecd5a36b19b0100f14c4e0dcde1d0b116bd7cec1778a1d309` |
| 4.2 recovery_vendor.img | `6b3e7ed5c6146496a0d7a2de9182f3731ee4840de579e0e53f29c36426241551` |
| 已做过 V2 的替代输入 | `3fab978d315d2cde3e061b54ca352e6c185e4d3c329b5e6c331e0c606a95dd6a` |

用 `sha256sum "$HOME"/dby-input/*.img` 核对输入。不同批次镜像可能同名，遇到哈希不符请核对来源，不要删除脚本中的校验条件。

## 3. 选择一条打包路径

**从原机 TWRP 开始**，将上表前三项分别命名为 recovery_ramdisk.img、twrp.img 和 recovery_vendor.img。

```bash
src="$HOME/dby-input"
.venv/bin/python dby/pack_v57.py --stock "$src/recovery_ramdisk.img" \
  --base "$src/twrp.img" --vendor "$src/recovery_vendor.img" --variant v71
```

**从已匹配的 V2 中间镜像开始**，使用同一原厂头、recovery_vendor.img 与 v2.img。

```bash
src="$HOME/dby-input"
.venv/bin/python dby/pack_v57.py --stock "$src/recovery_ramdisk.img" \
  --base "$src/v2.img" --vendor "$src/recovery_vendor.img" --variant v71
```

文件名 pack_v57.py 沿用历史命名。脚本复用 [xixiaobei-bei 的华为打包工具](dby/mha/pack_recovery_huawei.py)，读取 CPIO、替换原界面、保留所需的厂商运行环境，并安装 Skyward 主程序、配置、触控初始化和字体。启动入口是 /sbin/recovery。重新压缩后更新头部并补齐至 32 MiB。

### V68 的 Recovery 策略

[media_policy.py](dby/media_policy.py) 只接受指纹匹配的厂商镜像和 Recovery init。原厂 recovery_vendor 在启动时提供 /sepolicy，V68 将一份针对本设备的策略放到 /dbysepol，并仅调整 Recovery init 对单体策略的读取路径。无需写入 recovery_vendor。不要复制此修改到其他型号或不同底包。

策略授权差异为 `allow recovery media_rw_data_file:{ file dir } setattr;`。SELinux 对同一对象类型使用相同规则，不局限于某个目录或某个 ZIP。其他权限不变。构建器固定校验原策略、原 init、修改后的策略摘要以及路径长度。源文件有任何变更应重新审查策略，不能沿用旧的数字标识。

## 4. 检查输出

```bash
img="out/DBY-W09-Skyward-v0.7.0-MHA-v71-recovery_ramdisk.img"
wc -c "$img"
sha256sum "$img"
cat out/verify-v71.json
```

预期大小为 33554432 字节。打包器重新读取生成文件，核对文件内容、软链接、ELF 架构和动态符号。JSON 是本地离线校验信息，boot_verified 字段不表示设备是否已启动。编译路径和工具链差异可能改变二进制摘要，Release 的 SHA256SUMS 只用于验证对应的下载文件。

## 5. 代码导航

| 文件 | 职责 |
| --- | --- |
| [设备配置](devices/dby-w09-42.toml) | DBY 设备标识和运行参数。文件名中的 42 指底包来源。 |
| [界面与硬件](crates/skyward/src/ui.rs) | 横屏显示、触控、背光、唤醒、振动、挂载页和 Fastbootd 交接。 |
| [逻辑分区](crates/skyward/src/dby_mount.rs) | 校验映射、识别文件系统、限制只读挂载、交接前释放设备。 |
| [程序入口](crates/skyward/src/main.rs) | Recovery 启动和命令行入口。DBY 读取 super 默认使用元数据槽 0，不推断设备具备 A/B 启动槽。 |
| [共享文件创建](crates/skyward-files/src/lib.rs) | DBY 共享文件在创建时继承系统安全标签和 media_rw 组，隔离当前线程的 umask。 |
| [备份任务入口](crates/skyward/src/backup.rs) | 单槽 DBY 独立校验 userdata 挂载和内部存储位置，限制为媒体文件。 |
| [DBY 文件归档](crates/skyward-backup/src/dby.rs) | 生成分卷、校验并提取到新目录。拒绝跨目录路径、链接和特殊设备。 |
| [镜像构造](dby/pack_v57.py) | 校验源文件、组装 ramdisk、嵌入设备文件、生成镜像。 |
| [Fastbootd 查询](dby/check_fastbootd.py) | 只读核对分区布局和容量，默认鸿蒙五项，AOSP 传入 --layout aosp。 |

## 6. 维护新版本

更新构建输出、打包版本及 README 下载链接。发布前核对分区大小和 SHA-256，保持源码提交与版本标签一一对应。镜像和 SHA256SUMS 放在同一 GitHub Release。原厂输入、个人备份、账号授权、设备日志和本地校验报告不进入公开仓库。

旧版本的制作方法可查阅 [V38 归档](https://github.com/SPtY-DuDu/skyward-dby-w09/tree/v38)。不要混用不同版本的打包脚本和二进制文件。


## V70 原生 IMG 安装路径

[DBY 安装器](crates/skyward-install/src/dby.rs) 在设备标识存在时单独处理镜像，不调用上游 A/B 目标枚举。匹配的 Recovery 镜像保存在内存中，先校验长度、非稀疏格式、固定头部字段、Android boot ID、零填充和内嵌配置。写入 recovery_ramdisk 时仅在 HWDBY 单槽环境下，要求 by-name 链接解析到 /dev/block/sda20、内核 PARTNAME 匹配且容量为 32 MiB。硬件布局不符时停止，不能仅修改分区名移植到另一设备。

[界面](crates/skyward/src/ui.rs) 为此目标提交空槽位列表。滑动确认后再次检查电量和目标，再使用原有写入与回读流程。签名来源需由使用者独立核对。

扫描从 /sys/class/block 下带 partition 的节点读取 PARTNAME 和扇区数，并读取 super 的第 0 份逻辑分区元数据。物理目标必须通过 by-name、块设备、挂载、holders、只读状态及容量检查。选择其他物理分区需在界面上额外确认风险，确认时再次检查目标可用性。该模式不验证通用镜像与所选分区的兼容性，super 另有元数据检查。逻辑分区只列出，不进行重建或调整大小。

可在仓库根目录用已生成镜像离线检查识别与损坏拦截，测试只读本地文件。

```bash
DBY_IMAGE="$PWD/out/DBY-W09-Skyward-v0.7.0-MHA-v71-recovery_ramdisk.img" cargo +1.100.0 test --locked -p skyward-install --lib dby_ -- --include-ignored
```


## V71 · Fastbootd 容量适配

实现见 [dby_lp.cpp](dby/dby_lp.cpp) 和 [打包脚本](dby/pack_v57.py)。对应 AOSP [分区表更新流程](https://github.com/aosp-mirror/platform_system_core/blob/android-11.0.0_r48/fs_mgr/liblp/writer.cpp)、[分区打开接口](https://github.com/aosp-mirror/platform_system_core/blob/android-11.0.0_r48/fs_mgr/liblp/include/liblp/partition_opener.h) 和 [Fastbootd 命令处理](https://github.com/aosp-mirror/platform_system_core/blob/android-11.0.0_r48/fastboot/device/commands.cpp)。

1. 使用匹配的原厂库链接适配器。打包时依次核对 fastbootd、liblp.so、libc++.so 的指纹，检查适配器架构和动态依赖。只替换该 fastbootd 的 liblp.so 依赖名为等长的 libdb.so，适配器仍调用原始 liblp.so。其他进程不加载此适配器。不要将此库放进 Android 系统。
2. 确认 super 对应 sda37，物理容量为 7,692,353,536 字节，LP v10.0 元数据记录 7,516,192,768 字节，双元数据槽、首逻辑扇区 2048、对齐 1 MiB。兼容处理沿用表内范围和对齐，不改 GPT 和 super 节点。其他布局保持原库的容量查询。
3. 将重新生成的元数据与目标槽的主、副本逐字节比较。两份均一致才直接完成。实际改变大小时仍由 liblp 校验并写入，按写入范围同步回读。不要把分区表元数据槽当成系统 A/B 槽。
4. 此库依赖指定平台 C++ ABI，升级底包需重新核对接口、符号、所有权和库指纹。编译环境使用 Android API 30、NDK r27d 头文件、平台 libc++ ABI。发布镜像使用 Linux Clang 14 配合 NDK sysroot，构建脚本可用 NDK 自带 Clang。不同编译器产物哈希可能不同。

## V74 只读诊断

在 Recovery 中执行 `adb shell /sbin/recovery dby-check-data` 可检查当前 vendor 提供的 fstab、userdata 节点和挂载关系。执行 `adb shell /sbin/recovery dby-check-super /sdcard/Download/super.img` 可检查已打开存储上的镜像、容量、映射和候选目标。两个命令均不写分区，不会验证整个 ROM 能否启动。无线依赖仍取自 V73 的组件包，使用 v74 标签里的脚本打包。
