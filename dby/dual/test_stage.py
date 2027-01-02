"""Exercise selector control flow using an isolated, fake syscall layer on Linux."""
from pathlib import Path
import tempfile,subprocess
s=Path('dby/dual/stage.c').read_text()
prefix=r'''
#include <sys/stat.h>
#include <linux/loop.h>
#include <linux/dm-ioctl.h>
#include <sys/ioctl.h>
#include <linux/mount.h>
#include <linux/reboot.h>
#include <stdio.h>
#include <stdlib.h>
#include <fcntl.h>
#include <string.h>
#include <assert.h>
#include <setjmp.h>
#include "vendor.h"
typedef unsigned long U;
typedef long L;
static L simulate(const char*, L,L,L,L,L);
#define AT -100
#define S(n,a,b,c,d,e) simulate(#n,(L)(a),(L)(b),(L)(c),(L)(d),(L)(e))
'''
s=prefix+s[s.index('#define open('):s.index('__attribute__((used,noreturn))')]
s+=r'''
static int moves, test, consumed, writes, mapped, reboots;
static jmp_buf env;
#define OP(x) (!strcmp(name,#x))
static L simulate(const char *name,L a,L b,L c,L d,L e){
 if(OP(openat)){
  const char *p=(char*)b;
  if(!strcmp(p,SYS "/class/misc/device-mapper/dev"))return 31;
  if(!strcmp(p,"/dby/dm"))return 32;
  if(!strcmp(p,"/init.android"))return 30;
  if(!strcmp(p,PRIMARY))return test==12?1:-1;
  if(!strcmp(p,DEFAULT))return test>=11&&test<=13?1:-1;
  if(!strcmp(p,FLAG))return test==0||(test>=11&&test<=13)?-1:1;
  if(!strcmp(p,FSTAB)){assert(consumed&&mapped==7);return 2;}
  if(!strcmp(p,ROOT "ready"))return test==3?-1:3;
  if(!strcmp(p,SYS "/class/block/sda10/uevent"))return 4;
  if(!strcmp(p,SYS "/class/block/sda40/uevent"))return 5;
  if(strstr(p,"/class/block/loop"))return 6;
  for(int i=0;i<7;i++)if(!strcmp(p,images[i])){
    assert(consumed);
    assert((c&O_ACCMODE)==((i<2||i>=5)?O_RDONLY:O_RDWR));
    return 10+i;
  }
  if(!strcmp(p,"/dby/loop")||!strcmp(p,VOL))return 9;
  abort();
 }
 if(OP(read)){
  if(a==31)return sprintf((char*)b,"10:236\n");
  if(a==6)return sprintf((char*)b,"7:%d\n",(mapped+8)*8);
  const char *p=a==4?"MAJOR=8\nMINOR=10\nPARTNAME=cache\n":a==5?"MAJOR=259\nMINOR=29\nPARTNAME=userdata\n":ID;
  memcpy((void*)b,p,strlen(p));return strlen(p);
 }
 if(OP(renameat)){moves++;consumed=1;return test==13?-1:0;}
 if(OP(unlinkat)&&!strcmp((const char*)b,FLAG)){if(test==2)return -1;consumed++;return 0;}
 if(OP(newfstatat)){struct stat *st=(void*)c;st->st_mode=0040700;st->st_uid=0;return 0;}
 if(OP(fstat)){struct stat *st=(void*)b;st->st_mode=0100600;st->st_uid=0;st->st_nlink=1;st->st_size=(a==13&&test>=14?16UL<<30:sizes[a-10])-(test==4&&a==13);return 0;}
 if(OP(pread64)){
  if(a==13&&(d==1028||d==1048)){*(unsigned*)b=d==1048?2:(test==14?16:12)*262144;return 4;}
  if(a==30){assert(d==47655&&c==17);memcpy((void*)b,"fstab/compatible",17);return test==8?-1:17;}
  if(c==1124){memcpy((void*)b,expected_vendor,c);if(test==5)((char*)b)[0]=0;}
  else memcpy((void*)b,d==1024?"\xe2\xe1\xf5\xe0":"\x53\xef\0\0",4);
  return c;
 }
 if(OP(pwrite64)){assert(a==30&&d==47659&&c==1);return 1;}
 if(OP(ioctl)&&a==32){
  struct dm_ioctl *q=(void*)c;
  assert(mapped<=2||mapped>=6);
  if((U)b==DM_DEV_CREATE)q->dev=test==10?6:(mapped<=2?mapped-1:mapped-4);
  if((U)b==DM_TABLE_LOAD){
   struct dm_target_spec *t=(void*)((char*)q+q->data_start);
   assert(q->flags==DM_READONLY_FLAG&&q->target_count==1);
   assert(t->length==sizes[mapped-1]/512&&!strcmp(t->target_type,"linear"));
   char p[24];sprintf(p,"7:%d 0",(mapped+7)*8);assert(!strcmp(p,(char*)(t+1)));
  }
  return test==9?-1:0;
 }
 if(OP(ioctl)){if(test==6)return -1;mapped++;return 0;}
 if(OP(mknodat)&&!strcmp((char*)b,"/dby/loop"))assert(d==7*256+(mapped+8)*8);
 if(OP(write)){assert(a==2&&strstr((char*)b,"dm-0 /system")&&strstr((char*)b,"loop10 /metadata"));writes++;return c;}
 if(OP(reboot)){reboots++;longjmp(env,1);}
 if(OP(syncfs)&&test==7)return -1;
 return 0;
}
int main(void){
 for(test=0;test<16;test++){
  moves=consumed=writes=mapped=reboots=0;
  if(!setjmp(env))choose();
  assert(writes==(test==1||test==8||test==11||test==14));
  assert(reboots==((test>=4&&test<=6)||(test>=8&&test<=10)||test==15));
  if(test==11)assert(moves==2);
  if(test==12||test==13)assert(!mapped);
  if(test==1)assert(mapped==7&&consumed==1);
  if(test==0||test==2||test==3||test==7)assert(!mapped);
 }
 puts("16 selector scenarios passed");
}
'''
with tempfile.TemporaryDirectory(dir='out/v77') as tmp:
 p=Path(tmp)/'simulate'
 subprocess.run(['gcc','-Iout/v77','-x','c','-','-o',str(p)],input=s.encode(),check=True)
 subprocess.run([str(p)],check=True)
