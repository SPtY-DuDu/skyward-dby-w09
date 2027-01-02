/* DBY-W09 one-shot selector, inserted before the original init.real.
 * Static arm64 Linux ABI, no Android services or external executables. */
#include <asm/unistd.h>
#include "vendor.h"
#include <asm/stat.h>
#include <asm/fcntl.h>
#include <linux/loop.h>
#include <linux/dm-ioctl.h>
#include <asm/ioctl.h>
#include <linux/mount.h>
#include <linux/reboot.h>
typedef unsigned long U;
typedef long L;
#define AT -100
static L call(L n,L a,L b,L c,L d,L e){
 register L x0 asm("x0")=a,x1 asm("x1")=b,x2 asm("x2")=c,x3 asm("x3")=d,x4 asm("x4")=e,x8 asm("x8")=n;
 asm volatile("svc 0":"+r"(x0):"r"(x1),"r"(x2),"r"(x3),"r"(x4),"r"(x8):"memory","cc");
 return x0;
}
#define S(n,a,b,c,d,e) call(__NR_##n,(L)(a),(L)(b),(L)(c),(L)(d),(L)(e))
#define open(p,flags) S(openat,AT,p,(flags)|O_CLOEXEC|O_NOFOLLOW,0,0)
#define close(f) S(close,f,0,0,0,0)
#define rm(p) S(unlinkat,AT,p,0,0,0)
#define dir(p) S(mkdirat,AT,p,0700,0,0)
#define unmount(p) S(umount2,p,2,0,0,0)
#define node(p,d) S(mknodat,AT,p,060600,d,0)
#define FSTAB "/first_stage_ramdisk/fstab.qcom"
#define VOL "/dby/vol"
#define SYS "/dby/sys"
#define ROOT VOL "/local/skyward76/"
#define DEFAULT VOL "/recovery/skyward/default77"
#define PENDING VOL "/recovery/skyward/pending77"
#define PRIMARY VOL "/recovery/skyward/primary77"
#define FLAG VOL "/recovery/skyward/boot76"
#define ID "DBY76-L24-v116\n"
static const char table[]=
 "/dev/block/dm-0 /system ext4 ro wait,first_stage_mount\n"
 "/dev/block/dm-1 /vendor erofs ro wait,first_stage_mount\n"
 "/dev/block/dm-2 /odm erofs ro wait,first_stage_mount\n"
 "/dev/block/dm-3 /mnt/vendor/hw_product erofs ro wait,first_stage_mount\n"
 "/dev/block/loop11 /data ext4 noatime,nosuid,nodev,noauto_da_alloc wait,first_stage_mount,quota\n"
 "/dev/block/loop10 /metadata ext4 rw,noatime,nosuid,nodev wait,first_stage_mount\n";
static const char *images[]={ROOT "system.img",ROOT "vendor.img",ROOT "metadata.img",ROOT "data.img",ROOT "cache.img",ROOT "odm.img",ROOT "hw_product.img"};
static const U sizes[]={3122057216UL,720900096,32UL<<20,12UL<<30,64UL<<20,50589696,118784};
static int eq(const char *a,const char *b,U n){
 for(U i=0;i<n;i++)if(a[i]!=b[i])return 0;
 return 1;
}
static int readfile(const char *p,char *b,int n){
 int f=open(p,O_RDONLY|O_NONBLOCK);
 if(f<0)return -1;
 int r=S(read,f,b,n,0,0);close(f);return r;
}
static int marker(const char *p){
 char b[sizeof ID];
 return readfile(p,b,sizeof b)==sizeof(ID)-1 && eq(b,ID,sizeof(ID)-1);
}
static int number(char *p){
 int n=0;while(*p>='0'&&*p<='9')n=n*10+*p++-'0';return n;
}
static int find(const char *path,const char *name,U len){
 char buf[1024];
 for(int i=0;i<80;i++){
  int n=readfile(path,buf,sizeof(buf)-1);
  if(n>0){
   buf[n]=0;
   int ma=-1,mi=-1,ok=0;
   for(int k=0;k<n;k++)if(!k||buf[k-1]=='\n'){
    if(k+6<n&&eq(buf+k,"MAJOR=",6))ma=number(buf+k+6);
    if(k+6<n&&eq(buf+k,"MINOR=",6))mi=number(buf+k+6);
    if(k+len<=(U)n&&eq(buf+k,name,len))ok=1;
   }
   if(ok&&ma>0&&mi>=0&&mi<256)return ma*256+mi;
   return -1;
  }
  L ts[]={0,50000000};S(nanosleep,ts,0,0,0,0);
 }
 return -1;
}
static int volume(const char *type,int dev){
 if(dev<0||node("/dby/raw",dev))return 0;
 int rc=S(mount,"/dby/raw",VOL,type,MS_NOSUID|MS_NODEV|MS_NOEXEC|MS_NOATIME,0);

 rm("/dby/raw");return rc==0;
}
static void restart(void){
 S(sync,0,0,0,0,0);
 S(reboot,LINUX_REBOOT_MAGIC1,LINUX_REBOOT_MAGIC2,LINUX_REBOOT_CMD_RESTART,0,0);
 for(;;)S(exit_group,1,0,0,0,0);
}
static int loopdev(int i){
 // Loop partition scanning changes the minor-number stride between kernels.
 static const char *paths[]={
  SYS "/class/block/loop8/dev",SYS "/class/block/loop9/dev",
  SYS "/class/block/loop10/dev",SYS "/class/block/loop11/dev",
  SYS "/class/block/loop12/dev",SYS "/class/block/loop13/dev",
  SYS "/class/block/loop14/dev"};
 char dev[24];
 int n=readfile(paths[i],dev,sizeof(dev)-1);
 if(n<0){
  if(node("/dby/ctl",10*256+237))return -1;
  int ctl=open("/dby/ctl",O_RDWR);
  rm("/dby/ctl");
  if(ctl<0)return -1;
  int added=S(ioctl,ctl,LOOP_CTL_ADD,8+i,0,0);
  close(ctl);
  if(added!=8+i)return -1;
  n=readfile(paths[i],dev,sizeof(dev)-1);
 }
 if(n<4||dev[0]!='7'||dev[1]!=':'||dev[n-1]!='\n')return -1;
 dev[n]=0;
 int minor=number(dev+2);
 if(minor<8+i||minor>1048575||minor%(8+i))return -1;
 return 7*256+(minor&255)+((U)(minor&~255)<<12);
}
// vold resolves the hardware DT's logical names through device-mapper.
// Map only read-only ROM images. Never replace an existing name.
static int alias(int i,int ld){
 static const char *names[]={"system","vendor",0,0,0,"odm","hw_product"};
 char dev[16];
 if(!names[i]||readfile(SYS "/class/misc/device-mapper/dev",dev,16)!=7||
    !eq(dev,"10:236\n",7)||S(mknodat,AT,"/dby/dm",020600,2796,0))return 0;
 int fd=open("/dby/dm",O_RDWR);
 rm("/dby/dm");
 if(fd<0)return 0;
 U minor=(ld&255)|((U)ld>>20<<8);
 U cmds[]={DM_DEV_CREATE,DM_TABLE_LOAD,DM_DEV_SUSPEND};
 for(int k=0;k<3;k++){
  union {U align;unsigned char buf[512];} msg;
  for(U j=0;j<sizeof msg;j++)msg.buf[j]=0;
  struct dm_ioctl *q=(void*)msg.buf;
  q->version[0]=4;q->data_size=sizeof msg;q->data_start=sizeof *q;
  for(int j=0;names[i][j];j++)q->name[j]=names[i][j];
  if(k==1){
   q->flags=DM_READONLY_FLAG;q->target_count=1;
   struct dm_target_spec *t=(void*)(msg.buf+sizeof *q);
   t->length=sizes[i]/512;t->next=sizeof *t+24;
   const char *s="linear";
   for(int j=0;s[j];j++)t->target_type[j]=s[j];
   char *p=(char*)(t+1);
   *p++='7';*p++=':';
   U div=1;while(minor/div>=10)div*=10;
   for(;div;div/=10)*p++='0'+minor/div%10;
   *p++=' ';*p='0';
  }
  int rc=S(ioctl,fd,cmds[k],q,0,0);

  if(rc){close(fd);return 0;}
  if(k==0 && ((q->dev&255)|((q->dev>>20)<<8))!=(U)(i<2?i:i-3)){
   close(fd);return 0;
  }
 }
 close(fd);return 1;
}
static int setup(int i){
 int ro=i<2||i>=5;
 int f=open(images[i],(ro?O_RDONLY:O_RDWR)|O_NONBLOCK);

 struct stat st;
 if(f<0||S(fstat,f,&st,0,0,0)||(st.st_mode&0170000)!=0100000||st.st_uid||st.st_nlink!=1||
    (i==3 ? ((U)st.st_size<(4UL<<30)||(U)st.st_size>(96UL<<30)||((U)st.st_size% (1UL<<30))) : (U)st.st_size!=sizes[i]))return 0;
 unsigned char b[4];
 if(S(pread64,f,b,4,i==1||i>=5?1024:1080,0)!=4)return 0;
 if(i==1||i>=5){if(!eq((char*)b,"\xe2\xe1\xf5\xe0",4))return 0;}
 else if(b[0]!=0x53||b[1]!=0xef)return 0;
 if(i==3){
  unsigned blocks,log;
  if(S(pread64,f,&blocks,4,1028,0)!=4||S(pread64,f,&log,4,1048,0)!=4||
     log!=2||(U)blocks*4096!=(U)st.st_size)return 0;
 }
 if(i==1){
  char t[1124];
  if(S(pread64,f,t,sizeof t,5998040,0)!=sizeof t||!eq(t,expected_vendor,sizeof t))return 0;
 }
 int ld=loopdev(i);

 if(ld<0||node("/dby/loop",ld))return 0;
 int l=open("/dby/loop",ro?O_RDONLY:O_RDWR);
 rm("/dby/loop");
 int rc=l<0?l:S(ioctl,l,LOOP_SET_FD,f,0,0);

 if(rc)return 0;
 close(f);close(l);return !ro||alias(i,ld);
}
static void choose(void){
 if(dir("/dby")||dir(SYS)||dir(VOL))return;
 if(S(mount,"sysfs",SYS,"sysfs",MS_RDONLY|MS_NOSUID|MS_NODEV|MS_NOEXEC,0))return;
 int c=find(SYS "/class/block/sda10/uevent","PARTNAME=cache\n",sizeof("PARTNAME=cache\n")-1);
 if(!volume("ext4",c))goto done;
 int primary=marker(PRIMARY),once=marker(FLAG),persistent=marker(DEFAULT);
 int active=!primary&&(once||persistent);
 if(primary||once||active){
  int root=open(VOL,O_RDONLY|O_DIRECTORY);
  // Disarm the default during setup. Early failures fall back to crDroid.
  if(root<0||(once&&rm(FLAG))||(primary&&rm(PRIMARY))||
     (active&&persistent&&S(renameat,AT,DEFAULT,AT,PENDING,0))||
     S(syncfs,root,0,0,0,0))active=0;
  if(root>=0)close(root);
 }
 if(S(umount2,VOL,0,0,0,0)) {unmount(VOL);goto done;}
 if(!active)goto done;
 int dev=find(SYS "/class/block/sda40/uevent","PARTNAME=userdata\n",sizeof("PARTNAME=userdata\n")-1);

 if(!volume("f2fs",dev))goto done;
 struct stat st;
 if(S(newfstatat,AT,VOL "/local",&st,256,0)||(st.st_mode&0170022)!=0040000||st.st_uid||
    S(newfstatat,AT,VOL "/local/skyward76",&st,256,0)||(st.st_mode&0170077)!=0040000||st.st_uid||!marker(ROOT "ready")){
unmount(VOL);goto done;
 }
 for(int i=0;i<7;i++)if(!setup(i))restart();
 if(unmount(VOL))restart();
 int fd=open(FSTAB,O_WRONLY|O_TRUNC);

 if(fd<0||S(write,fd,table,sizeof(table)-1,0,0)!=sizeof(table)-1)restart();
 close(fd);
 // Only the in-memory first-stage executable on the secondary path.
 // DT fstab describes the physical super. Use the ramdisk table instead.
 fd=open("/init.android",O_RDWR);
 char key[17];
 if(fd<0||S(pread64,fd,key,sizeof key,47655,0)!=sizeof key||
    !eq(key,"fstab/compatible",sizeof key)||
    S(pwrite64,fd,"2",1,47659,0)!=1)restart();
 close(fd);


 if(persistent){
  if(!volume("ext4",c))restart();
  int root=open(VOL,O_RDONLY|O_DIRECTORY);
  if(root<0||S(renameat,AT,PENDING,AT,DEFAULT,0)||S(syncfs,root,0,0,0,0))restart();
  close(root);
  if(S(umount2,VOL,0,0,0,0))restart();
 }
done:

 unmount(SYS);
}
__attribute__((used,noreturn)) void run(L *stack){
 char **args=(char**)(stack+1);
 if(S(getpid,0,0,0,0,0)!=1){
  S(exit_group,64,0,0,0,0);
  __builtin_unreachable();
 }
 choose();
 S(execve,"/init.dby",args,args+stack[0]+1,0,0);
 restart();
 __builtin_unreachable();
}
asm(".global _start\n_start: mov x0,sp\n b run\n");
