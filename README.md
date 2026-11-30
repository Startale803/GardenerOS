# GardenerOS 实验4：多道程序与协作式调度

基于实验3批处理系统改造为支持多道程序与协作式调度的 RISC-V 操作系统：

- `user/`：新增 `build.py` 为各应用定制链接基址（`0x80400000`、`0x80420000`、`0x80440000`），新增 `sys_yield`/`yield_`（系统调用号 124），实现 `00write_a`、`01write_b`、`02write_c` 三个交替让出 CPU 的测试应用。
- `os/`：拆分 `config.rs`、`loader.rs` 与 `task/` 模块，初始化时一次性加载全部应用，为每个任务分配独立的用户栈与内核栈，并通过 `__switch` 与 `TaskManager` 实现协作式轮转调度。
- `verification/`：容器实测构建日志、ELF 头、生成的 `link_app.S` 与 QEMU 运行输出。
