# GardenerOS 实验5：分时多任务与抢占式调度

基于实验4多道程序内核实现分时多任务与基于时钟中断的抢占式调度：

- `os/`：新增 `timer.rs` 与 `sbi::set_timer` 封装时钟读写与定时中断触发，在 `config.rs` 新增 `CLOCK_FREQ`，在 `syscall` 中新增 `sys_get_time`（系统调用号 169），在 `trap/mod.rs` 开启 S 态时钟中断并响应 `SupervisorTimer` 执行抢占切换，在 `main.rs` 初始化中断与首次定时器触发。
- `user/`：新增 `sys_get_time`/`get_time` 封装，实现 `00power_3`、`01power_5`、`02power_7`（无主动 `yield_` 的计算型任务）与 `03sleep`（基于 `get_time` 休眠 3000 ms）四个测试应用。
- `verification/`：容器实测构建日志、ELF 头、`link_app.S` 与 QEMU 运行输出。
