#include <sys/socket.h>
#include <net/if.h>
#include <sys/ioctl.h>
#include <stdio.h>
#include <errno.h>
#include <unistd.h>
#include <string.h>
unsigned int __wrap_if_nametoindex(const char *name){
 struct ifreq r={0};
 if (!name || strlen(name)>=IFNAMSIZ){errno=ENODEV; return 0;}
 strcpy(r.ifr_name,name);
 int s=socket(AF_INET,SOCK_DGRAM|SOCK_CLOEXEC,0);
 if(s<0)return 0;
 int rc=ioctl(s,SIOCGIFINDEX,&r),err=errno;
 close(s);
 if(rc<0){errno=err;return 0;}
 return r.ifr_ifindex;
}
