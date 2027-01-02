"""Create a local Skyward installer from the matching uncompressed logical images."""
from pathlib import Path
from zipfile import ZipFile, ZIP_STORED
import hashlib
d=Path('out/v77')
spec={'system':3122057216,'vendor':720900096,'odm':50589696,'hw_product':118784}
calls=[]
tmp=d/'DBY76-LineageOS24-v116.zip.part'
with ZipFile(tmp,'w',compression=ZIP_STORED) as z:
 for name,size in spec.items():
  src=(d if name=='vendor' else d/'compare')/(name+'.img')
  assert src.stat().st_size==size
  parts=[]
  h=hashlib.sha256()
  with src.open('rb') as f:
   left=size
   while left:
    part='payload/%s.%02d'%(name,len(parts))
    parts.append(part)
    count=min(left,512<<20)
    with z.open(part,'w') as out:
     while count:
      buf=f.read(min(4<<20,count));assert buf
      h.update(buf);out.write(buf)
      left-=len(buf);count-=len(buf)
  calls.append(f"payload {name}.img {size} {h.hexdigest()} "+' '.join(parts))
  print(name,h.hexdigest(),flush=True)
 script=Path('dby/dual/installer.sh').read_text().replace('@IMAGES@','\n'.join(calls))
 z.writestr('META-INF/com/google/android/update-binary',script)
 z.writestr('META-INF/com/google/android/updater-script','# DBY-W09 Skyward install\n')
 (d/'update-binary').write_text(script,newline='\n')
with ZipFile(tmp) as z:
 assert not z.testzip()
 assert z.read('META-INF/com/google/android/update-binary')==script.encode()
assert tmp.stat().st_size<2**32
print('verified',tmp.stat().st_size)
tmp.replace(tmp.with_suffix(''))
