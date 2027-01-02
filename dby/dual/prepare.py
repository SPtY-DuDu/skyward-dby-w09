from pathlib import Path
import hashlib,sys,struct,json
p=Path('out/v77')
src=p/'compare'
def vendor():
 orig=(src/'fstab.qcom').read_bytes()
 assert hashlib.sha256(orig).hexdigest()=='f98cfa796419192b9e5dc38760d90b6bd31076eeea64750dff15d4e06a169713'
 lines=orig.splitlines(keepends=True)
 lines[2]=b'/dev/block/loop12 /cache ext4 nosuid,nodev,noatime wait,check,nofail\n'
 lines[1]=b'/dev/block/loop11 /data ext4 noatime,nosuid,nodev,noauto_da_alloc wait,first_stage_mount,quota\n'
 new=b''.join(lines)
 new+=b'#'+b' '*(len(orig)-len(new)-2)+b'\n'
 assert len(new)==len(orig)==1124 and b'userdata' not in new and b'formattable' not in new
 (p/'vendor.h').write_text('static const char expected_vendor[]='+json.dumps(new.decode())+';\n')
 (p/'lineage.fstab').write_bytes(new)
 if 'patch' in sys.argv:
  import shutil
  dst=p/'vendor.img'
  shutil.copyfile(src/'vendor.img',dst)
  with dst.open('r+b') as f:
   f.seek(-64,2);print('vendor tail',f.read(4))
   f.seek(5998040);assert f.read(len(orig))==orig
   f.seek(5998040);f.write(new)
vendor()
