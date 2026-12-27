# GardenerOS 实验7：进程管理

基于实验6虚拟内存内核实现完整的进程管理机制与交互式用户 Shell：

- `os/build.rs`、`os/src/loader.rs`：生成 `_app_names` 应用名表，实现按应用名查找与加载（`get_app_data_by_name`）及应用列表打印（`list_apps`）。
- `os/src/task/`：新增 PID 回收分配与内核栈 RAII 管理（`pid.rs`）、支持父子进程树与 `fork`/`exec` 的进程控制块（`task.rs`）、基于双端队列的 FIFO 任务管理器（`manager.rs`）、解耦处理器当前状态与调度循环的处理器管理（`processor.rs`），以及 `initproc` 初始化与僵尸进程/孤儿进程回收（`mod.rs`）。
- `os/src/mm/`、`os/src/sbi.rs`、`os/src/syscall/`、`os/src/trap/`：扩展地址空间深拷贝（`from_existed_user`）、页表字符串与可变引用翻译（`translated_str`、`translated_refmut`）、SBI 控制台字符读取（`console_getchar`），以及 `sys_read`、`sys_getpid`、`sys_fork`、`sys_exec`、`sys_waitpid` 系统调用。
- `user/`：引入用户态动态堆（`buddy_system_allocator`），实现 `initproc`、`user_shell`、`forktest`、`hello_world` 等用户进程并封装相关系统调用接口。
- `verification/`：容器实测构建日志、ELF 头、`link_app.S` 与 QEMU 交互运行输出。
