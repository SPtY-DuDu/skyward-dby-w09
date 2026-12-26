# SPDX-License-Identifier: AGPL-3.0-or-later
from pathlib import Path
import sys,struct,subprocess,lzma,hashlib,io,json,re
from elftools.elf.elffile import ELFFile
D=Path(__file__).resolve().parent
PIN='3033931ea4f2999ecd5a36b19b0100f14c4e0dcde1d0b116bd7cec1778a1d309'
RC='system/etc/init/hw/init.rc'
FONT='twres/fonts/wqy-microhei.ttf'
def sha(x):return hashlib.sha256(x).hexdigest()
def require(x,msg):
 if not x:raise ValueError(msg)
def align(i,n=4):return (i+n-1)//n*n
def u(x,i):return struct.unpack_from('<I',x,i)[0]
def le(i):return struct.pack('<I',i)
def unpack(x):
 require(len(x)==33554432 and x[:8]==b'ANDROID!' and u(x,36)==2048 and not any(u(x,i) for i in [8,24,40]),'Not DBY ramdisk')
 n=u(x,16)
 z=x[2048:2048+n]
 require(not any(x[2048+n:]),'Unexpected trailing data')
 raw=lzma.decompress(z,format=lzma.FORMAT_ALONE)
 entries={};i=0
 while True:
  h=raw[i:i+110]
  require(h[:6]==b'070701','CPIO magic')
  a=[int(h[j:j+8],16) for j in range(6,110,8)]
  start=i+110;end=start+a[11];off=align(end)
  name=raw[start:end-1].decode().removeprefix('./')
  last=align(off+a[6])
  if name=='TRAILER!!!':
   require(not any(raw[last:]),'CPIO tail')
   return raw,entries,i
  if name in entries:
   require(name!=RC and not name.startswith('skyward/'),'Ambiguous '+name)
   duplicate=name+'#previous'
   while duplicate in entries:duplicate+='#'
   entries[duplicate]=entries.pop(name)
  require(name not in entries and last<=len(raw),'Bad entry '+name)
  entries[name]=(i,off,last,raw[off:off+a[6]],a)
  i=last
def symbols(g):
 def elf(data):return ELFFile(io.BytesIO(data))
 prog=elf(g['skyward/skyward'][3])
 interp=next(s.get_interp_name() for s in prog.iter_segments() if s['p_type']=='PT_INTERP')
 require(interp.lstrip('/') in g,interp)
 libs=[s.needed for s in prog.get_section_by_name('.dynamic').iter_tags('DT_NEEDED')]
 missing={s.name for s in prog.get_section_by_name('.dynsym').iter_symbols() if s.name and s['st_shndx']=='SHN_UNDEF' and s['st_info']['bind']!='STB_WEAK'}
 for lib in libs:
  obj=elf(g['system/lib64/'+lib][3])
  missing-={s.name for s in obj.get_section_by_name('.dynsym').iter_symbols() if s['st_shndx']!='SHN_UNDEF'}
 require(not missing,'Missing symbols '+str(missing))
 return libs

import gzip
VENDOR='6b3e7ed5c6146496a0d7a2de9182f3731ee4840de579e0e53f29c36426241551'
LIB='vendor/lib64/libthp_v3.so'
STOCK='3887498ce1d921c9a003840a3d2099572a629235ed33f4dc8e9fcb3a9f7b8b1a'
def touch_lib(p):
 z=p.read_bytes()
 require(sha(z)==VENDOR,'recovery_vendor mismatch')
 raw=gzip.decompress(z[2048:2048+u(z,16)])
 i=0
 while raw[i:i+6]==b'070701':
  a=[int(raw[i+j:i+j+8],16) for j in range(6,110,8)]
  name=raw[i+110:i+109+a[11]].decode().removeprefix('./')
  off=align(i+110+a[11])
  if name==LIB:
   data=raw[off:off+a[6]]
   require(sha(data)==STOCK,'Unexpected touch library')
   return data
  i=align(off+a[6])
 raise ValueError('No THP library')
