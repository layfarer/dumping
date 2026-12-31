#set document(title: "Linux Boot Process và File System")
#set page(paper: "a4", margin: (x: 2.1cm, y: 1.7cm), numbering: "1")
#set text(lang: "vi", size: 10.5pt)
#set par(justify: true, leading: 0.68em)
#set heading(numbering: "1.1")
#show heading: set text(fill: black)
#show heading.where(level: 1): it => { pagebreak(weak: true)
  block(below: 1em, text(size: 17pt, it)) }
#show heading.where(level: 2): it => block(above: 1.4em, below: 0.8em, text(size: 13pt, it))
#show heading.where(level: 3): it => block(above: 1.1em, below: 0.6em, text(size: 11pt, it))
#set table(stroke: 0.5pt + luma(150), inset: 6pt)
#show table: set par(justify: false)
#show table.cell.where(y: 0): strong
#show raw.where(block: true): it => block(width: 100%, inset: (left: 12pt, y: 5pt), stroke: (left: 1.5pt + luma(150)), text(size: 9pt, it))

#let note(title, body) = block(width: 100%, inset: (left: 12pt, y: 5pt), stroke: (left: 3pt + black), above: 1em, below: 1em)[
  #text(weight: "bold")[#title] \ #body]
#let tb(cols, ..c) = align(center, block(above: 1em, below: 1em, table(columns: cols, align: left, ..c)))
// Color is used only inside figures.
#let cell(body, c, w: 1fr) = box(width: 100%, inset: 6pt, fill: c, stroke: 0.5pt + luma(80), align(center, text(size: 9pt, body)))
#let blue1 = rgb("#cfe2ff")
#let green1 = rgb("#d4efd4")
#let orange1 = rgb("#ffe2bd")
#let red1 = rgb("#ffd0d0")
#let fields(cols, ..items) = grid(columns: cols, ..items)

#let flow(..steps) = stack(spacing: 3pt, ..steps.pos().enumerate().map(((i, s)) => stack(spacing: 3pt,
  if i > 0 { align(center, text(size: 9pt)[↓]) }, box(width: 80%, cell(s.at(0), s.at(1))))))

#align(center)[
  #text(size: 22pt, weight: "bold")[Linux Boot Process và File System]
  #v(2pt)
  #text(size: 11pt, fill: luma(80))[Từ lúc bấm nút nguồn đến login prompt, và cách Linux tổ chức dữ liệu.]
]
#v(8pt)
#note[Phạm vi][Tài liệu lấy x86-64 với UEFI và systemd làm trường hợp chính, có so sánh với BIOS và ARM. Chi tiết như tên file, đường dẫn và default khác nhau giữa các distro, nên hãy kiểm tra trên máy thật.]
#{ set text(size: 8.5pt)
  block(text(size: 13pt, weight: "bold")[Mục lục])
  columns(2, outline(title: none, depth: 2, indent: 1.2em)) }

= Tổng quan boot process
Boot là chuỗi bàn giao quyền điều khiển. Mỗi giai đoạn chỉ biết đủ để tìm, nạp và chạy giai đoạn kế tiếp.

#figure(kind: image, caption: [Chuỗi boot trên x86-64 với UEFI.])[
  #flow(([Power on, CPU chạy tại *reset vector*], red1), ([*Firmware* (UEFI hoặc BIOS): POST, chọn boot device], orange1),
    ([*Bootloader* (GRUB, systemd-boot): nạp kernel và initramfs], orange1), ([*Kernel*: khởi tạo memory, scheduler, driver], green1),
    ([*initramfs* `/init`: tìm và mount root file system thật], green1), ([*systemd* (PID 1): khởi động service theo dependency], blue1),
    ([*Login*: getty hoặc display manager], blue1))]

= Firmware

== Reset vector và POST
Khi có điện và nguồn đã ổn định, CPU được reset và lấy instruction đầu tiên tại một địa chỉ cố định gọi là *reset vector* (trên x86 là `0xFFFFFFF0`). Địa chỉ này trỏ vào flash chứa firmware. Lúc này DRAM chưa được khởi tạo.

Firmware khởi tạo CPU, *memory controller*, chipset và các device cần để boot. *POST* (Power-On Self-Test) kiểm tra hardware cơ bản. Lỗi nghiêm trọng thường được báo bằng beep code hoặc đèn LED.

== Legacy BIOS và MBR
BIOS chạy CPU ở *real mode* 16 bit. Nó đọc sector đầu tiên (512 byte) của boot device vào địa chỉ `0x7C00` rồi nhảy tới đó. Sector này là *MBR* (Master Boot Record).

#figure(kind: image, caption: [Layout của MBR, tổng 512 byte.], grid(columns: (5fr, 3fr, 2fr),
  cell([Boot code (446 byte)], orange1), cell([Partition table (64 byte)], green1), cell([`0x55AA` (2 byte)], blue1)))

446 byte quá nhỏ cho một bootloader đầy đủ, nên bootloader phải chia thành nhiều stage. Partition table của MBR chỉ có 4 *primary partition* và với sector 512 byte chỉ địa chỉ hóa được khoảng 2 TiB.

== UEFI và GPT
*UEFI* hiểu được partition table và file system. Nó đọc một file executable (định dạng PE/COFF, đuôi `.efi`) từ *ESP* (EFI System Partition), thường là FAT32. Danh sách *boot entry* và thứ tự boot nằm trong *NVRAM*. Nếu không có entry phù hợp, ví dụ trên USB, UEFI dùng đường dẫn fallback `\EFI\BOOT\BOOTX64.EFI`.

*GPT* (GUID Partition Table) dùng địa chỉ 64 bit, thường hỗ trợ 128 partition, có CRC và một bản backup ở cuối disk.

#tb((auto, 1fr, 1fr), [Tiêu chí], [BIOS], [UEFI],
 [Chế độ CPU], [16 bit real mode], [32 hoặc 64 bit],
 [Tìm bootloader], [Code trong MBR], [File `.efi` trên ESP],
 [Partition table], [Thường là MBR], [Thường là GPT],
 [Secure Boot], [Không], [Có])

== Secure Boot
Với *Secure Boot*, firmware chỉ chạy executable có chữ ký được tin cậy. Nhiều distro dùng *shim*, một loader nhỏ được Microsoft ký. Shim xác minh GRUB, GRUB xác minh kernel. User có thể thêm key riêng qua *MOK* (Machine Owner Key), ví dụ để ký kernel module tự build. Chuỗi xác minh này gọi là *chain of trust*. Secure Boot không mã hóa dữ liệu, việc đó là của *disk encryption*.

= Bootloader

== Nhiệm vụ
Bootloader chọn kernel, nạp *kernel image* và *initramfs* vào memory, truyền *kernel command line*, rồi chuyển quyền điều khiển cho kernel.

== GRUB 2
Trên BIOS, GRUB gồm `boot.img` trong MBR và `core.img` nằm ở khoảng trống sau MBR (hoặc *BIOS boot partition* trên GPT). `core.img` đủ khả năng đọc file system để nạp module và config trong `/boot/grub`. Trên UEFI, GRUB là một file `.efi`.

File `grub.cfg` được sinh tự động. Hãy sửa `/etc/default/grub` rồi chạy lại công cụ sinh config.

```zsh
sudo nvim /etc/default/grub
sudo update-grub                                # Debian, Ubuntu.
sudo grub2-mkconfig -o /boot/grub2/grub.cfg     # Fedora, RHEL.
```

== Lựa chọn khác
- *systemd-boot*: boot manager đơn giản, chỉ cho UEFI, dùng file entry dạng text.
- *EFI stub*: kernel tự là một EFI executable, firmware nạp trực tiếp.
- *UKI* (Unified Kernel Image): gói kernel, initramfs và command line vào một file `.efi` có thể ký.
- *U-Boot*: phổ biến trên embedded và ARM. Kernel thường nhận mô tả hardware qua *Device Tree*, còn PC thường dùng *ACPI*.

== Kernel command line
#tb((auto, 1fr), [Tham số], [Ý nghĩa],
 [`root=UUID=...`], [Root file system.],
 [`ro`, `rw`], [Mount root read-only hoặc read-write lúc đầu.],
 [`quiet`], [Giảm log trên console.],
 [`console=ttyS0,115200`], [Đưa console ra serial port.],
 [`systemd.unit=rescue.target`], [Boot vào rescue mode.],
 [`init=/bin/sh`], [Chạy shell thay cho init.])

Xem command line của lần boot hiện tại bằng `cat /proc/cmdline`.

= Kernel initialization

== Giải nén và khởi tạo sớm
Trên x86, kernel image là `vmlinuz` (định dạng *bzImage*) gồm một đoạn setup code và phần kernel đã nén. Code đầu tiên chuyển CPU sang *long mode*, dựng page table ban đầu, giải nén kernel, có thể đặt nó ở địa chỉ ngẫu nhiên (*KASLR*), rồi nhảy vào kernel chính.

== start_kernel
`start_kernel()` là hàm C khởi tạo phần độc lập kiến trúc. Thứ tự dưới đây đã được rút gọn.

```python
def start_kernel():
    setup_arch()          # Read firmware memory map and command line.
    mm_init()             # Page allocator, slab allocator, vmalloc.
    sched_init()          # Scheduler and run queues.
    irq_and_time_init()   # Interrupt handlers and timers.
    console_init()        # Early messages become visible.
    vfs_caches_init()     # Dentry and inode caches, initial rootfs.
    rest_init()           # Create the first threads.

def rest_init():
    spawn(kernel_init)    # Becomes PID 1.
    spawn(kthreadd)       # PID 2, parent of kernel threads.
    cpu_idle_loop()       # The boot thread becomes PID 0 (idle).
```

`kernel_init` khởi động các CPU còn lại (*SMP*), chạy *initcall* để khởi tạo driver và subsystem, giải nén initramfs, rồi `execve` chương trình init trong user space. Đây là lúc chuyển từ *kernel space* sang *user space* lần đầu.

== Driver và module
Driver có thể *built-in* (biên dịch vào kernel) hoặc là *loadable module* (`.ko`). Khi kernel phát hiện device, nó phát *uevent*. `udev` trong user space nhận event, nạp module phù hợp bằng `modprobe` và tạo tên trong `/dev`.

= initramfs

== Vì sao cần
Để mount root, kernel cần driver của disk controller và file system. Root còn có thể nằm trên *LVM*, *RAID*, volume mã hóa *LUKS* hoặc network. Đưa mọi thứ vào kernel sẽ làm kernel rất lớn. *initramfs* là một root file system tạm nằm trong RAM, chứa đúng công cụ và module cần thiết.

== Hoạt động
initramfs là *cpio archive* (thường được nén), được giải vào *rootfs* dạng `ramfs` hoặc `tmpfs`. Kernel chạy `/init` bên trong.

```python
def initramfs_init():
    mount_pseudo_filesystems()     # /proc, /sys, /dev.
    load_storage_modules()         # e.g. nvme, ext4.
    assemble_raid_and_lvm()
    unlock_luks()                  # May ask for a passphrase.
    mount(root_device, "/sysroot")
    switch_root("/sysroot", "/sbin/init")   # Free initramfs, exec real init.
```

*initrd* là cơ chế cũ, dùng một block device trong RAM và cần file system driver. Tên file `initrd.img` vẫn còn trên một số distro dù nội dung là initramfs. Công cụ tạo gồm `initramfs-tools` (`update-initramfs -u`), `dracut` và `mkinitcpio`.

= systemd và user space

== PID 1
Init là process đầu tiên trong user space. Nó nhận nuôi các *orphan process* và không được phép thoát, nếu thoát kernel sẽ *panic*. Trên đa số distro hiện nay `/sbin/init` là symlink tới *systemd*. Một số hệ dùng OpenRC, runit hoặc SysV init.

== Unit và target
systemd quản lý hệ thống bằng *unit*.

#tb((auto, 1fr), [Loại], [Quản lý],
 [`.service`], [Daemon hoặc task.],
 [`.socket`], [Socket activation: chỉ chạy service khi có kết nối.],
 [`.mount`, `.automount`], [Mount point.],
 [`.device`], [Device do udev báo.],
 [`.timer`], [Lập lịch, thay cho một phần việc của cron.],
 [`.target`], [Nhóm unit, đánh dấu một mốc boot.])

Chuỗi target thông thường: `local-fs.target` → `sysinit.target` → `basic.target` → `multi-user.target` → `graphical.target`. `default.target` trỏ tới đích mong muốn. Các unit không phụ thuộc nhau được khởi động song song.

== Dependency và ordering
Hai khái niệm này độc lập.

- `Wants=` và `Requires=` cho biết unit nào cần được kéo vào. `Wants=` là phụ thuộc yếu.
- `After=` và `Before=` cho biết thứ tự. Nếu chỉ có `Requires=` thì hai unit vẫn có thể chạy song song.

```ini
[Unit]
Description=Demo web server
Wants=network-online.target
After=network-online.target

[Service]
ExecStart=/usr/local/bin/demo-server
Restart=on-failure
User=demo

[Install]
WantedBy=multi-user.target
```

`systemctl enable` tạo symlink để unit chạy khi boot, còn `start` chạy ngay. `systemctl enable --now` làm cả hai. systemd dùng *cgroup* để theo dõi mọi process của một service và giới hạn resource.

== Login
`getty` mở terminal và gọi `login`, sau đó xác thực qua *PAM* rồi chạy shell. Trên desktop, *display manager* (GDM, SDDM) đảm nhiệm. Login shell đọc file cấu hình, ví dụ `.zprofile` và `.zshrc` với zsh.

= Debug và recovery

== Đo và đọc log
```zsh
journalctl -b                     # Log of the current boot.
journalctl -b -1 -p err           # Errors from the previous boot (persistent journal).
sudo dmesg --level=err,warn       # Kernel ring buffer.
systemctl --failed                # Units that failed.
systemd-analyze                   # Time spent in each boot phase.
systemd-analyze blame             # Slowest units.
systemd-analyze critical-chain    # Chain that delayed the target.
```

== Lỗi theo giai đoạn
#tb((1fr, 1fr, 1.4fr), [Triệu chứng], [Giai đoạn], [Hướng kiểm tra],
 [Không có gì trên màn hình], [Firmware], [Nguồn, RAM, beep code.],
 [`grub rescue>`], [Bootloader], [GRUB không tìm thấy file của nó, kiểm tra partition.],
 [`Unable to mount root fs`], [Kernel], [`root=` và initramfs.],
 [Rơi vào shell của initramfs], [initramfs], [UUID sai, thiếu module, LUKS hoặc LVM.],
 [`emergency mode`], [systemd], [Dòng lỗi trong `/etc/fstab`, file system hỏng.])

*rescue.target* là môi trường single-user với các mount cơ bản. *emergency.target* tối thiểu hơn. Khi không boot được, dùng live USB, mount root rồi `chroot` để sửa.

== Shutdown
`systemctl poweroff` dừng unit theo thứ tự ngược, gửi `SIGTERM` rồi `SIGKILL` cho process còn lại, sync dữ liệu, unmount hoặc remount read-only, rồi yêu cầu firmware tắt nguồn.

= File system: khái niệm nền tảng

== Everything is a file
Linux đưa nhiều tài nguyên về cùng interface `open`, `read`, `write`, `close`: file thường, directory, device, pipe, socket. Không phải mọi thứ đều có tên trong file system, ví dụ network socket, nhưng vẫn được dùng qua *file descriptor*.

#tb((auto, auto, 1fr), [Ký hiệu `ls -l`], [Loại], [Ghi chú],
 [`-`], [Regular file], [Chuỗi byte.],
 [`d`], [Directory], [Ánh xạ tên sang inode.],
 [`l`], [Symbolic link], [Chứa đường dẫn đích.],
 [`c`], [Character device], [Luồng byte, ví dụ terminal.],
 [`b`], [Block device], [Truy cập theo block, ví dụ disk.],
 [`p`], [Named pipe (FIFO)], [IPC.],
 [`s`], [Unix domain socket], [IPC hai chiều.])

== Block, inode, dentry, superblock
- *Block*: đơn vị cấp phát của file system, thường 4 KB.
- *Superblock*: metadata của toàn file system như kích thước, số inode, feature và trạng thái.
- *Inode*: metadata của một file gồm type, permission, owner, size, timestamp, link count và vị trí dữ liệu. Inode *không chứa tên file*.
- *Directory entry*: cặp (tên, inode number) lưu trong directory. *Dentry* là object trong memory của kernel để cache kết quả tra tên.

== Hard link và symbolic link
*Hard link* là thêm một tên trỏ tới cùng inode. *Symbolic link* là một file riêng chứa đường dẫn.

#tb((auto, 1fr, 1fr), [Tiêu chí], [Hard link], [Symbolic link],
 [Inode], [Chung với đích], [Riêng],
 [Khác file system], [Không], [Có],
 [Trỏ tới directory], [User không được tạo], [Có],
 [Xóa tên gốc], [Dữ liệu vẫn còn], [Link bị *dangling*])

```zsh
echo hello > a.txt
ln a.txt hard.txt
ln -s a.txt soft.txt
ls -li a.txt hard.txt soft.txt    # a.txt and hard.txt share one inode number.
```

`rm` thực chất gọi `unlink`: xóa directory entry và giảm link count. Dữ liệu chỉ được thu hồi khi link count bằng 0 *và* không còn process nào mở file.

== File descriptor
Kernel dùng ba cấu trúc: *descriptor table* riêng cho mỗi process, *open file table* (giữ file offset và flags) và inode. FD 0, 1, 2 là stdin, stdout, stderr.

#figure(kind: image, caption: [Đường đi từ file descriptor tới dữ liệu.], grid(columns: (1fr, auto, 1fr, auto, 1fr, auto, 1fr), column-gutter: 4pt, align: horizon,
  cell([fd table], blue1), [→], cell([open file], green1), [→], cell([inode], orange1), [→], cell([data block], red1)))

Sau `fork`, parent và child dùng chung open file entry nên chung offset. Hai lần `open` cùng một file tạo hai entry với offset độc lập. `dup2` làm hai FD cùng trỏ một entry, đó là cơ chế của shell redirection.

== Path resolution
```python
def resolve(path, cwd, root):
    node = root if path.startswith("/") else cwd
    for name in path.split("/"):
        if name in ("", "."):
            continue
        check_search_permission(node)          # Need x on every directory.
        node = dcache_lookup(node, name) or node.fs.lookup(node, name)
        if node is None:
            raise FileNotFoundError(path)
        node = follow_mounts_and_symlinks(node)   # Simplified.
    return node
```

= Permission và ownership

== rwx
Mỗi inode có owner (user), group và ba bộ quyền cho *user*, *group*, *others*. Giá trị: r = 4, w = 2, x = 1. Ví dụ `750` là `rwxr-x---`.

#tb((auto, 1fr, 1fr), [Quyền], [Với file], [Với directory],
 [r], [Đọc nội dung.], [Liệt kê tên.],
 [w], [Sửa nội dung.], [Tạo, xóa, đổi tên entry (cần thêm x).],
 [x], [Thực thi.], [Đi xuyên qua và truy cập entry.])

Quyền xóa file phụ thuộc vào directory chứa nó, không phụ thuộc quyền w của file. `umask` loại bớt quyền khi tạo mới: với umask `022`, file thường thành `644` và directory thành `755`.

== Special bit và mở rộng
- *SUID*: executable chạy với effective UID của owner, ví dụ `passwd`.
- *SGID*: chạy với group của file. Trên directory, file mới kế thừa group.
- *Sticky bit*: trong directory như `/tmp`, user chỉ xóa được file của mình (trừ owner của directory và root).
- *ACL* (`getfacl`, `setfacl`) cấp quyền chi tiết theo từng user.
- *Capabilities* chia nhỏ quyền root. *SELinux* và *AppArmor* là lớp *mandatory access control*.

= Directory tree và mounting

== FHS
Linux có một cây duy nhất bắt đầu từ `/`. *FHS* (Filesystem Hierarchy Standard) quy ước vị trí.

#tb((auto, 1fr), [Đường dẫn], [Nội dung],
 [`/bin`, `/sbin`, `/lib`], [Chương trình và library, trên nhiều distro là symlink vào `/usr`.],
 [`/boot`], [Kernel, initramfs, file của bootloader.],
 [`/dev`], [Device node.],
 [`/etc`], [Cấu hình hệ thống.],
 [`/home`, `/root`], [Home của user và của root.],
 [`/mnt`, `/media`], [Mount tạm và removable media.],
 [`/opt`], [Software bên thứ ba.],
 [`/proc`, `/sys`], [Thông tin process và kernel.],
 [`/run`], [Dữ liệu runtime, mất sau reboot.],
 [`/srv`], [Dữ liệu của service.],
 [`/tmp`], [File tạm.],
 [`/usr`], [Phần lớn chương trình, library, tài liệu.],
 [`/var`], [Dữ liệu thay đổi: log, cache, spool, database.])

== Mount và fstab
*Mount* gắn một file system vào một directory gọi là *mount point*. Nội dung cũ của directory bị che cho tới khi unmount. Mỗi dòng `/etc/fstab` có 6 field: device, mount point, type, options, dump và thứ tự fsck.

```text
UUID=1111-aaaa  /          ext4  defaults,noatime  0 1
UUID=2222-bbbb  /home      ext4  defaults          0 2
UUID=ABCD-1234  /boot/efi  vfat  umask=0077        0 1
```

Dùng UUID thay cho `/dev/sda1` vì tên device có thể đổi. Sau khi sửa, chạy `sudo findmnt --verify` và `sudo mount -a` trước khi reboot. *Mount namespace* cho mỗi container một cây mount riêng.

= VFS và các file system

== VFS
*VFS* (Virtual File System) là lớp trừu tượng trong kernel. System call làm việc với VFS, còn mỗi file system cài đặt các operation của nó. Bốn object chính là *superblock*, *inode*, *dentry* và *file*.

#figure(kind: image, caption: [I/O stack rút gọn.])[#flow(([Application và libc], red1), ([System call interface], orange1),
  ([VFS, dentry cache, inode cache], green1), ([File system (ext4, XFS, Btrfs) và page cache], green1),
  ([Block layer: blk-mq, I/O scheduler], blue1), ([Device driver (NVMe, SCSI) và hardware], blue1))]

== ext4 on-disk layout
ext4 chia partition thành *block group* (với block 4 KB, mỗi group thường là 128 MiB). Một group có thể chứa bản sao superblock và group descriptor, *block bitmap*, *inode bitmap*, *inode table* và data block. Feature *flex_bg* gom metadata của nhiều group lại với nhau.

- *Extent*: mô tả một dải block liên tục (vị trí đầu và độ dài), gọn hơn block map của ext2 và ext3. File lớn hoặc phân mảnh dùng *extent tree*.
- *Delayed allocation*: hoãn chọn block tới lúc writeback để cấp phát liên tục hơn.
- *HTree*: index hash cho directory lớn.
- Số inode được định khi `mkfs`, nên có thể hết inode dù còn dung lượng.

== Journaling
Một thao tác như tạo file phải sửa nhiều cấu trúc. Nếu mất điện giữa chừng, file system sẽ không nhất quán. *Journaling* ghi mô tả thay đổi vào *journal* và đánh dấu *commit* trước khi ghi vào vị trí chính (*checkpoint*). Sau crash chỉ cần *replay* transaction đã commit.

#tb((auto, 1fr), [Mode của ext4], [Hành vi],
 [`data=journal`], [Journal cả data và metadata. An toàn nhất, chậm hơn.],
 [`data=ordered`], [Default. Ghi data xuống trước khi commit metadata liên quan.],
 [`data=writeback`], [Chỉ journal metadata, không đảm bảo thứ tự data. Sau crash có thể thấy dữ liệu cũ.])

Journaling giữ cấu trúc nhất quán, không đảm bảo dữ liệu mới nhất đã nằm trên disk và không thay cho backup.

== So sánh file system
#tb((auto, 1fr), [File system], [Đặc điểm],
 [ext4], [Ổn định, default phổ biến.],
 [XFS], [Tốt với file lớn và I/O song song. Không shrink được.],
 [Btrfs], [Copy-on-write, checksum, snapshot, subvolume, compression.],
 [F2FS], [Thiết kế cho flash.],
 [vfat, exFAT], [Trao đổi giữa nhiều OS, ESP dùng FAT. Không có Unix permission.],
 [tmpfs], [Nằm trong memory, có thể dùng swap.],
 [overlayfs], [Chồng layer read-only và writable, dùng cho container.],
 [NFS], [File system qua network.])

*Pseudo file system* không lưu trên disk: `proc` (process và tham số kernel), `sysfs` (device và driver), `devtmpfs` (device node), `cgroup2` (resource control).

= Ghi dữ liệu an toàn

== Page cache và writeback
`write` thường chỉ chép dữ liệu vào *page cache* và đánh dấu page dirty, kernel ghi xuống disk sau. `fsync` yêu cầu đẩy data và metadata của file xuống storage bền vững.

== Atomic replace
Để thay nội dung một file mà sau crash vẫn còn bản cũ hoặc bản mới, ghi vào file tạm rồi `rename`.

```python
import os

def atomic_write(path, data):
    tmp = path + ".tmp"
    with open(tmp, "wb") as f:       # Real code should use a unique name.
        f.write(data)
        f.flush()                    # User buffer to kernel.
        os.fsync(f.fileno())         # Page cache to device.
    os.replace(tmp, path)            # Atomic rename on the same file system.
    fd = os.open(os.path.dirname(path) or ".", os.O_RDONLY)
    os.fsync(fd)                     # Persist the directory entry.
    os.close(fd)
```

== Storage layer bên dưới
*Partition* chia disk. *LVM* gom *physical volume* thành *volume group* rồi cắt ra *logical volume*. *md RAID* ghép nhiều disk để tăng tốc hoặc dự phòng. *LUKS* mã hóa block device. RAID không thay cho backup.

= Công cụ, thuật ngữ và bài tập

== Lệnh quan sát
```zsh
lsblk -f                  # Block devices, file system types, UUIDs.
findmnt                   # Mount tree.
df -h                     # Space usage.
df -i                     # Inode usage.
du -xsh /var              # Size of a directory tree.
stat file                 # Inode metadata.
sudo lsof +L1             # Deleted files that are still open.
fd -t l . /etc            # Symbolic links under /etc.
sudo fsck -N /dev/sdXN    # Dry run. Never repair a mounted file system.
```

== Glossary
#tb((auto, 1fr), [Term], [Giải thích ngắn],
 [Bootloader], [Chương trình nạp kernel.],
 [cgroup], [Nhóm process để theo dõi và giới hạn resource.],
 [ESP], [Partition chứa file `.efi`.],
 [Extent], [Dải block liên tục.],
 [initramfs], [Root file system tạm trong RAM.],
 [Inode], [Metadata và vị trí dữ liệu của file.],
 [Journal], [Log thay đổi để phục hồi sau crash.],
 [Mount point], [Directory nơi gắn file system.],
 [POST], [Tự kiểm tra hardware khi bật máy.],
 [Superblock], [Metadata của toàn file system.],
 [Target], [Nhóm unit của systemd.],
 [udev], [Quản lý device trong user space.],
 [VFS], [Lớp interface chung cho các file system.])

== Bài tập
+ Vì sao kernel cần initramfs khi root nằm trên LUKS?
+ `df -h` còn trống nhiều nhưng không tạo được file mới. Nguyên nhân có thể là gì?
+ Xóa một log lớn đang được daemon mở mà dung lượng không giảm. Vì sao?
+ `Requires=b.service` mà không có `After=b.service` thì thứ tự thế nào?
+ Với umask `027`, file và directory mới có quyền gì (trường hợp thông thường)?

=== Đáp án
+ Cần công cụ user space để hỏi passphrase và mở volume trước khi mount root.
+ Hết inode (`df -i`), hết quota, hết reserved block dành cho user thường, hoặc file system bị remount read-only.
+ Inode còn được process mở. Dùng `lsof +L1` để tìm, rồi reload hoặc restart daemon.
+ Không có thứ tự, hai unit có thể khởi động song song.
+ File `640`, directory `750`.

== Đọc thêm
#set par(spacing: 0.6em)
- Manual page: `man boot`, `man bootup`, `man systemd.unit`, `man hier`, `man inode`, `man mount`.
- Linux kernel documentation, mục Filesystems và initramfs.
- CSAPP, chương 10 (System-Level I/O).
- Arpaci-Dusseau, _Operating Systems: Three Easy Pieces_, phần Persistence.
