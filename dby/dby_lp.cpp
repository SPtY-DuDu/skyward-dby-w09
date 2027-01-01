// SPDX-License-Identifier: AGPL-3.0-or-later
// DBY-W09 recovery, exclusively for the pinned Android liblp/fastbootd pair.
// ABI declarations follow AOSP system/core fs_mgr/liblp/include/liblp.
// Keep platform libc++'s ABI namespace, not the NDK application namespace.
#include <__config_site>
#undef _LIBCPP_ABI_NAMESPACE
#define _LIBCPP_ABI_NAMESPACE __1
#include <functional>
#include <memory>
#include <vector>
#include <string>
#include <string_view>
#include <unistd.h>
#include <fcntl.h>
#include <cstdio>
#include <cstring>
#include <android/fdsan.h>
#include <cstdlib>
#include <sys/stat.h>
using namespace std;
namespace android::fs_mgr {
struct BlockDeviceInfo{uint64_t size;uint32_t alignment,alignment_offset,logical_block_size;string partition_name;};
struct Fd{int f; ~Fd(){if(f>=0) android_fdsan_close_with_tag(f,
    android_fdsan_create_owner_tag(ANDROID_FDSAN_OWNER_TYPE_UNIQUE_FD, reinterpret_cast<uint64_t>(this)));}};
class IPartitionOpener {
 public:virtual ~IPartitionOpener()=default;
 virtual Fd Open(const string&,int)const=0;
 virtual bool GetInfo(const string&,BlockDeviceInfo*)const=0;
 virtual string GetDeviceString(const string&)const=0;
};
class PartitionOpener: public IPartitionOpener {
 public:Fd Open(const string&,int)const override;
 bool GetInfo(const string&,BlockDeviceInfo*)const override;
 string GetDeviceString(const string&)const override;
};

struct LpMetadata;
// Return using the platform's nontrivial, pointer-sized unique_ptr ABI.
// Ownership passes directly to the caller via guaranteed C++17 elision.
class MetadataBuilder {
 public:
 MetadataBuilder()=delete;
 ~MetadataBuilder()=default;
 static unique_ptr<MetadataBuilder> New(const string&,uint32_t);
 static unique_ptr<MetadataBuilder> New(const IPartitionOpener&,const string&,uint32_t);
};
using Writer = function<bool(int,const string&)>;
bool UpdatePartitionTable(const IPartitionOpener&, const string&, const LpMetadata&, uint32_t,const Writer&);
string SerializeMetadata(const LpMetadata&);

namespace {
constexpr uint64_t physical = 7692353536ULL;
constexpr uint64_t usable = 7516192768ULL;
constexpr uint32_t alignment = 1U << 20;
constexpr char super[] = "/dev/block/by-name/super";
bool isSuper(const string& n) { return n == "super" || n == super || n == "/dev/block/sda37"; }

// Preserve the on-disk allocation boundary and alignment. Never enlarge the
// LP allocation pool into the extra 168 MiB at the end of this DBY UFS LUN.
struct Dby : IPartitionOpener {
 const IPartitionOpener& base;
 explicit Dby(const IPartitionOpener& opener):base(opener){}
 Fd Open(const string& n,int flags)const override {return base.Open(n,flags);}
 string GetDeviceString(const string& n)const override {return base.GetDeviceString(n);}
 bool GetInfo(const string& n,BlockDeviceInfo* i)const override {
    if(!base.GetInfo(n,i)) return false;
    if(isSuper(n) && i->size==physical && i->logical_block_size==4096 &&
       i->alignment_offset==0 && i->alignment && alignment%i->alignment==0) {
       i->size=usable;
       i->alignment=alignment;
    }
    return true;
 }
};
bool matches(const string& n) {
 if(!isSuper(n))return false;
 char path[256];
 if(!realpath(super,path) || strcmp(path,"/dev/block/sda37"))return false;
 PartitionOpener native;
 BlockDeviceInfo i{};
 if(!native.GetInfo("super",&i) || i.size!=physical)return false;
 auto fd=native.Open("super",O_RDONLY);
 if(fd.f<0)return false;
 // LP v10.0, one device at the end of the tables, 2 x 64 KiB slots.
 uint32_t geo[3]{};
 if(pread(fd.f,geo,12,4096+40)!=12 || geo[0]!=65536 || geo[1]!=2 || geo[2]!=4096)return false;
 uint32_t hdr[32]{};
 if(pread(fd.f,hdr,128,12288)!=128 || hdr[0]!=0x414c5030 || hdr[1]!=10 ||
    hdr[2]!=128 || hdr[11]>65536-128 || hdr[30]!=1 || hdr[31]!=64 ||
    uint64_t(hdr[29])+64!=hdr[11])return false;
 struct Device {uint64_t first;uint32_t align,offset;uint64_t size;char name[36];uint32_t flags;};
 static_assert(sizeof(Device)==64);
 Device dev{};
 return pread(fd.f,&dev,sizeof(dev),12288+128+hdr[29])==sizeof(dev) &&
    dev.first==2048 && dev.align==alignment && !dev.offset && dev.size==usable &&
    !memcmp(dev.name,"super",6) && !dev.flags;
}
bool writeChecked(int fd,const string& data){
 const off_t pos=lseek(fd,0,SEEK_CUR);
 if(pos<0 || data.empty())return false;
 string readback(data.size(),0);
 const auto same=[&]{
    return pread(fd,readback.data(),data.size(),pos)==ssize_t(data.size()) && readback==data;
 };
 if(same())return true;
 size_t sent=0;
 while(sent<data.size()){
    auto n=write(fd,data.data()+sent,data.size()-sent);
    if(n<=0)return false;
    sent+=n;
 }
 return fsync(fd)==0 && same();
}
} // namespace

unique_ptr<MetadataBuilder> MetadataBuilder::New(const string& n,uint32_t slot){
 PartitionOpener native;
 if(!matches(n))return New(native,n,slot);
 return New(Dby(native),n,slot);
}

bool UpdatePartitionTable(const IPartitionOpener& opener,const string& n,const LpMetadata& md,uint32_t slot){
 if(!matches(n))return UpdatePartitionTable(opener,n,md,slot,writeChecked);
 if(slot>=2)return false;
 // A no-op is complete only if both on-disk copies already match the
 // requested serialized metadata byte for byte, including both checksums.
 const string blob=SerializeMetadata(md);
 if(blob.empty() || blob.size()>65536)return false;
 auto fd=opener.Open(n,O_RDONLY);
 if(fd.f<0)return false;
 string old(blob.size(),0);
 auto same=[&](off_t pos){
    return pread(fd.f,old.data(),old.size(),pos)==ssize_t(old.size()) && old==blob;
 };
 if(same(12288+65536*slot) && same(143360+65536*slot))return true;
 return UpdatePartitionTable(Dby(opener),n,md,slot,writeChecked);
}
bool UpdatePartitionTable(const string& n,const LpMetadata& md,uint32_t slot){
 return UpdatePartitionTable(PartitionOpener(),n,md,slot);
}
} // namespace android::fs_mgr
namespace std { inline namespace __1 { void __libcpp_verbose_abort(const char*, ...){abort();} } }
