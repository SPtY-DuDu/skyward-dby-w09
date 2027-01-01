# SPDX-License-Identifier: AGPL-3.0-or-later
# DBY-W09 adaptation of xixiaobei-bei/skyward-mha/tools/pack_recovery_huawei.py
from pack import *
from mha import pack_recovery_huawei as mha
import gzip
import argparse
parser=argparse.ArgumentParser()
parser.add_argument('--base', required=True, type=Path, help='DBY TWRP or V2 ramdisk')
parser.add_argument('--vendor', type=Path, help='4.2 recovery_vendor (needed for TWRP)')
parser.add_argument('--stock', required=True, type=Path, help='4.2 recovery_ramdisk')
parser.add_argument('--bin-dir', type=Path, default=D)
parser.add_argument('--out', type=Path, default=D.parent/'out')
parser.add_argument('--variant', choices=['v57','v58','v59','v60','v60.1','v61','v62','v63','v64','v65','v66','v67','v68','v69','v70','v71'], default='v71')
args=parser.parse_args()
x=args.base.read_bytes()
require(sha(x) in (PIN,'3fab978d315d2cde3e061b54ca352e6c185e4d3c329b5e6c331e0c606a95dd6a'),'DBY base')
stock=args.stock.read_bytes()
require(sha(stock)=='b2b9e3391927bd31684504e7dee7f527bdcbfe53d4bd325e5d1beeeaada7c3e1','4.2 header')
raw,g,_=unpack(x)
entries=mha.parse_cpio(raw)
drop=mha.DROP_NAMES|{'res','special_res','FFiles','skyward','sbin/foxstart.sh','sbin/fox_list_apps','sbin/clearthemes','sbin/decrypt','sbin/mmgui','sbin/magiskboot','thp_bringup_stock.sh','system/bin/recovery',*mha.COMMANDS}
es=[]
for e in entries:
 e.name=e.name.removeprefix('./')
 if not any(e.name==k or e.name.startswith(k+'/') for k in drop):es.append(e)
rc=mha.find(es,RC)
# Fold the surviving V1/V2 edits into an original TWRP base.
if sha(x)==PIN:
 require(args.vendor is not None,'--vendor required with TWRP')
 mha.find(es,LIB).data=touch_lib(args.vendor)
 rc.data=rc.data.replace(b'service recovery /sbin/recovery',b'service recovery /skyward/entry')
 rc.data=rc.data.replace(b'    start thp_bringup',b'    # DBY v2 uses vendor aptouch startup only')
require(rc.data.count(b'service recovery /skyward/entry')==1,'service')
rc.data=rc.data.replace(b'service recovery /skyward/entry',b'service recovery /sbin/recovery')
rc.data=re.sub(rb'(?m)^service thp_bringup .*\n(?:[ \t]+.*\n)*',b'',rc.data)
rc.data=re.sub(rb'(?m)^ +setprop persist.twrp.*\n',b'',rc.data)
# Charger-only service must not be started with the default recovery class.
rc.data=rc.data.replace(b'service charger /system/bin/charger\n',b'service charger /system/bin/charger\n    class charger\n')
require(b'thp_bringup' not in rc.data and b'/skyward/entry' not in rc.data,'old boot hook')
# Run once after boot, independently of the Skyward process.
rc.data += b"""
service dby_touch_ready /system/bin/sh /skyward/touch-ready.sh
    user root
    group root
    seclabel u:r:recovery:s0
    oneshot
"""
touch=b"""#!/system/bin/sh
exec >/tmp/dby-touch.log 2>&1
export PATH=/system/bin:/sbin
i=0
while [ ! -f /tmp/dby-frame-ready ] && [ "$i" -lt 40 ]; do
    sleep 0.2
    i=$((i+1))
done
echo frame_wait_steps=$i
sleep 0.5
echo before
getprop init.svc.aptouch
pidof aptouch_daemon
setprop ctl.restart aptouch
sleep 1
setprop ctl.start thp_on
echo after
getprop init.svc.aptouch
pidof aptouch_daemon
"""
res=D.parent/'resources/fonts'
src=D.parent/'crates/skyward-pack/src'
program=(args.bin_dir/f'skyward-{args.variant}').read_bytes()
init=(args.bin_dir/'system-init').read_bytes()
for buf in (program,init):
 elf=ELFFile(io.BytesIO(buf))
 require(elf.header.e_machine=='EM_AARCH64','architecture')
require(not any(s.header.p_type=='PT_INTERP' for s in elf.iter_segments()),'dynamic init')
require(all(k in program for k in [b'/skyward/dby-ui',b'/dev/graphics/fb0',b'input_mt_wrapper']),'patch markers')
files={'skyward/touch-ready.sh':touch,'sbin/recovery':program,'skyward/system-init':init,'skyward/dby-ui':b'DBY-W09\n','skyward/device.toml':(D.parent/'devices/dby-w09-42.toml').read_bytes(),'skyward/wqy-microhei.ttf':g[FONT][3],mha.MONO:(res/'KirkMono-Regular.ttf').read_bytes(),mha.MONO_LICENSE:(res/'KirkMono-OFL.txt').read_bytes(),mha.MTP_RC:(src/'mtp.rc').read_bytes()}
if args.variant == 'v71':
 for name,digest in {
    'system/lib64/liblp.so':'7f43106504171b151add92dbf120efcdf3b0c8435f2d8aa989c48af054afdfeb',
    'system/lib64/libc++.so':'dc1cffc50ba876929bc4ea9457800b98402d3473dc218594e31b9629aa0c5fc2',
    'system/bin/fastbootd':'2f5106f680dc5d2926571ed62e2edc1aeeccb8a49c30e4ebb4122e8a82f825bb'
 }.items():
  require(sha(mha.find(es,name).data)==digest,'Fastbootd ABI mismatch: '+name)
 adapter=(args.bin_dir/'libdbylp.so').read_bytes()
 require(ELFFile(io.BytesIO(adapter)).header.e_machine=='EM_AARCH64' and b'UpdatePartitionTable' in adapter,'LP adapter')
 # Link only the recovery fastbootd executable to the DBY adapter.
 # The adapter itself links to unmodified liblp.so. Keep the ELF layout.
 files['system/lib64/libdb.so']=adapter
 daemon=mha.find(es,'system/bin/fastbootd')
 lib=b'liblp.so\0'
 require(daemon.data.count(lib)==1,'unexpected liblp reference')
 daemon.data=daemon.data.replace(lib,b'libdb.so\0')
 dynamic=ELFFile(io.BytesIO(daemon.data)).get_section_by_name('.dynamic')
 require([t.needed for t in dynamic.iter_tags('DT_NEEDED')].count('libdb.so')==1,'DBY linkage')
if not mha.find(es,mha.TASK_PROFILES):files[mha.TASK_PROFILES]=(src/'task_profiles.json').read_bytes()
# Match the mixed text endings of the original Windows build.
for k in (mha.MONO_LICENSE,mha.MTP_RC,mha.TASK_PROFILES):
 if k in files:
  files[k]=files[k].replace(b'\r\n',b'\n').replace(b'\n',b'\r\n')
# DBY init reads /etc, while the base recovery ships /system/etc.
def config(name, obj):
 data=(json.dumps(obj,indent=2)+'\n').encode()
 files['etc/'+name]=files['system/etc/'+name]=data

groups=json.loads(mha.find(es,'system/etc/cgroups.json').data)
require(not groups.get('Cgroups') and groups['Cgroups2']['Path']=='/sys/fs/cgroup','cgroups baseline')
roots={'cpu':'/dev/cpuctl','cpuset':'/dev/cpuset','blkio':'/dev/blkio'}
groups['Cgroups']=[dict(Controller=k,Path=roots[k],Mode='0755',UID='system',GID='system',Optional=True)
                   for k in ('blkio','cpu','cpuset')]
config('cgroups.json',groups)
profiles=json.loads(files[mha.TASK_PROFILES] if mha.TASK_PROFILES in files else mha.find(es,mha.TASK_PROFILES).data)
require(not any(p['Name']=='HighPerformance' for p in profiles['Profiles']),'profile collision')
profiles['Profiles'].append(dict(Name='HighPerformance',Actions=[
 dict(Name='JoinCgroup',Params=dict(Controller='cpu',Path='foreground'))]))
config('task_profiles.json',profiles)
lines=['','# DBY-W09 foreground scheduling','on init']
for key,path in roots.items():
 child=path+'/foreground'
 lines.append(f'    mkdir {child} 0755 system system')
 if key=='cpuset':
  for item in ('mems','cpus'):
   lines.append(f'    copy {path}/{item} {child}/{item}')
 lines.extend([f'    chown system system {child}/tasks',f'    chmod 0664 {child}/tasks'])
rc.data+=('\n'.join(lines)+'\n').encode()
require(mha.find(es,'vendor/build.prop') is None,'unexpected vendor properties')
files['vendor/build.prop']=b'ro.vndk.version=30\n'
if args.variant in ('v69','v70','v71'):
 icu='system/lib64/libicu.so'
 if mha.find(es,icu) is None:
  files[icu]=(args.bin_dir/'libicu.so').read_bytes()
  require(ELFFile(io.BytesIO(files[icu])).header.e_machine=='EM_AARCH64','ICU architecture')
if args.variant in ('v67','v68','v69','v70','v71'):
 from media_policy import build
 require(args.vendor is not None,'V67 and later require --vendor recovery_vendor.img')
 init_entry=mha.find(es,'system/bin/init')
 files['dbysepol'],init_entry.data=build(args.vendor.read_bytes(),VENDOR,mha.parse_cpio,init_entry.data,directories=args.variant in ("v68","v69","v70","v71"))
for k,b in files.items():mha.replace_or_add(es,k,0o755 if k in ('sbin/recovery','skyward/system-init') else 0o644,b)
mha.add_link(es,'skyward/MiSansVF.ttf','/skyward/wqy-microhei.ttf')
for k in ['system/bin/recovery',*mha.COMMANDS]:mha.add_link(es,k,'/sbin/recovery')
for i,e in enumerate(es,1):
 if not e.ino:e.ino=0x600000+i
cpio=mha.write_cpio(es)
print('cpio',len(cpio),len(es),flush=True)
z=gzip.compress(cpio,compresslevel=7,mtime=0)
print('gzip',len(z),flush=True)
require(2048+len(z)<=len(stock),'oversize')
head=bytearray(stock[:2048])
head[16:20]=le(len(z))
head[576:608]=hashlib.sha1(le(0)+z+le(len(z))+le(0)).digest().ljust(32,b'\0')
y=(bytes(head)+z).ljust(len(stock),b'\0')
def check(y):
 require(y[:2048]==head and not any(y[2048+u(y,16):]),'header or padding')
 decoded=gzip.decompress(y[2048:2048+u(y,16)])
 require(decoded==cpio,'roundtrip')
 parsed=mha.parse_cpio(decoded)
 index={e.name:e for e in parsed}
 for k,b in files.items():require(index[k].data==b,k)
 for k in ['init','system/bin/init','system/bin/linker64','system/bin/sh','system/bin/adbd','sbin/recovery',RC]:require(k in index,k)
 require(index['system/bin/recovery'].data==b'/sbin/recovery','symlink')
 require(not any(k in index for k in ['twres','twrp','skyward/entry','skyward/skyward']),'old UI')
 table={k:(0,0,0,e.data) for k,e in index.items()}
 table['skyward/skyward']=table['sbin/recovery']
 return symbols(table)
libs=check(y)
args.out.mkdir(parents=True,exist_ok=True)
version,source=('v0.7.0','5a2e966b7be83ec82bda3d902cd0c0ef1ebc4f1e') if args.variant in ('v69','v70','v71') else ('v0.6.1','fdabdfe6ff9844f93cf4c0b193b1e454d8dbd745')
out=args.out/f'DBY-W09-Skyward-{version}-MHA-{args.variant}-recovery_ramdisk.img'
out.write_bytes(y)
require(sha(out.read_bytes())==sha(y),'disk')
report=dict(variant=args.variant,version=version,source=source,sha256=sha(y),stock=sha(stock),size=len(y),payload=len(z),spare=len(y)-align(len(z)+2048,2048),entries=len(es),libs=libs,program=sha(program),system_init=sha(init),boot_verified=False)
(args.out/f'verify-{args.variant}.json').write_text(json.dumps(report,indent=2))
print(report)
