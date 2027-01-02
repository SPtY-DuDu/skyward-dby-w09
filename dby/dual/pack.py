"""Build and sign a DBY-specific system ramdisk. Never writes a device."""
from pathlib import Path
import sys,hashlib,struct,gzip,ctypes as ct,subprocess as sp
sys.path.insert(0,'dby/mha')
import pack_recovery_huawei as mha
d=Path('out/v76')
avb=[sys.executable,sys.argv[1]]
key=Path(sys.argv[2])
b=(d/'source.img').read_bytes()
assert hashlib.sha256(b).hexdigest()=='79167b7deb8509d6adb75b3f0b5317aab144b87968b9cc4c14e63a20a14f78a6'
entries=mha.parse_cpio(gzip.decompress(b[2048:2048+struct.unpack_from('<I',b,16)[0]]))
old={e.name:e.data for e in entries}
assert 'init.dby' not in old and 'init.real' in old
mha.find(entries,'init.real').name='init.dby'
mha.replace_or_add(entries,'init.real',0o755,(d/'selector').read_bytes())
mha.find(entries,'init.real').ino=max(e.ino for e in entries)+1
raw=mha.write_cpio(entries)
lib=ct.CDLL('libdeflate.so.0')
lib.libdeflate_alloc_compressor.restype=ct.c_void_p
c=lib.libdeflate_alloc_compressor(12)
assert c
buf=ct.create_string_buffer(len(raw))
n=lib.libdeflate_gzip_compress(ct.c_void_p(c),raw,len(raw),buf,len(buf))
payload=buf.raw[:n]
assert gzip.decompress(payload)==raw
head=bytearray(b[:2048])
head[48:56]=b'DBY76-R1'
le=lambda i:struct.pack('<I',i)
head[16:20]=le(n)
head[576:608]=hashlib.sha1(le(0)+payload+le(n)+le(0)).digest().ljust(32,b'\0')
image=d/'ramdisk.img'
length=(2048+n+4095)//4096*4096
print('cpio gzip',n,'aligned',length,'room for footer',len(b)-length,flush=True)
assert length+8192<=len(b)
image.write_bytes((head+payload).ljust(length,b'\0'))
sp.run(avb+['add_hash_footer','--image',str(image),'--partition_name','ramdisk','--partition_size',str(3<<20),'--key',str(key),'--algorithm','SHA256_RSA2048'],check=True)
sp.run(avb+['resize_image','--image',str(image),'--partition_size',str(len(b))],check=True)
sp.run(avb+['verify_image','--image',str(image),'--key',str(key)],check=True)
out=image.read_bytes()
assert len(out)==len(b)
check={e.name:e.data for e in mha.parse_cpio(gzip.decompress(out[2048:2048+n]))}
assert check.pop('init.real')==(d/'selector').read_bytes()
check['init.real']=check.pop('init.dby')
assert check==old
image.replace(d/'DBY-W09-v76-ramdisk.img')
print(hashlib.sha256(out).hexdigest())
