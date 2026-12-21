# GardenerOS 实验6：内存管理

基于实验5分时多任务内核实现动态堆内存分配与 RISC-V SV39 虚拟内存地址空间管理：

- `os/src/mm/`：基于 `buddy_system_allocator` 实现内核动态堆分配；实现虚拟/物理地址与页号封装（`address.rs`）、栈式物理帧分配与 RAII 回收（`frame_allocator.rs`）、SV39 三级页表与跨空间缓冲区翻译（`page_table.rs`）、内核恒等映射与基于 `xmas-elf` 的用户 ELF 地址空间构建（`memory_set.rs`）。
- `os/src/trap/`、`os/src/task/`、`os/src/syscall/`：实现跳板机制（`.text.trampoline`）完成地址空间切换、基于 `Vec<TaskControlBlock>` 的任务管理与跨地址空间 `sys_write`。
- `user/`：所有应用统一链接至虚拟地址 `0x0`，移除 `build.py` 与 `clear_bss`，新增测试应用 `04vm_prime.rs`。
- `verification/`：容器实测构建日志、ELF 头、`link_app.S` 与 QEMU 运行输出。
