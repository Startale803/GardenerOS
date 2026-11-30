# GardenerOS 实验3：批处理与特权级

基于实验2最小化内核实现简单的 RISC-V 批处理操作系统，完成用户态运行时库与应用程序、应用程序二进制链接与加载、双栈（用户栈/内核栈）、Trap 上下文保存与恢复、系统调用分发处理以及 S/U 特权级切换与异常隔离。

## 目录结构

- `user/`：用户态运行时库 `user_lib`（`syscall`、`console`、`lang_items`、`linker.ld`）与 4 个用户应用程序：
  - `00hello_world.rs`：打印 `Hello, world!` 后在 U 态执行特权指令 `sret`，触发 `IllegalInstruction`。
  - `01store_fault.rs`：向空指针地址 `0x0` 写入，触发 `StoreFault` 访存异常。
  - `02power.rs`：循环计算 $3^i \bmod 10007$ 并通过 `sys_write`/`sys_exit` 正常退出。
  - `03fibonacci.rs`：自定义应用程序，计算前 20 项斐波那契数列及其总和（10945）并正常退出。
- `os/`：批处理操作系统内核（`build.rs`、`batch.rs`、`trap/`、`syscall/`、`main.rs`）。
- `bootloader/opensbi.bin`：OpenSBI v0.6 固件。
- `verification/`：容器实测构建日志、ELF 头、生成的 `link_app.S` 与 QEMU 运行输出。

## 运行

使用 `nightly-2026-05-08`、`riscv64gc-unknown-none-elf`、cargo-binutils、make 和 QEMU。

```sh
cd user && make build
cd ../os && make check && make run
```

## 实测结果

2026-11-30 在 openEuler 24.03、Rust `nightly-2026-05-08`、QEMU 11.0.0 和 OpenSBI v0.6 环境中验证通过：

- 用户程序入口均为 `0x80400000`，内核入口为 `0x80200000`。
- `qemu-riscv64` 单独执行时：`00hello_world` 输出 `Hello, world!` 后因 `sret` 触发非法指令终止；`02power` 与 `03fibonacci` 均正确输出并以状态码 0 退出。
- 批处理内核在 `qemu-system-riscv64` 中依次加载并执行 `app_0` ~ `app_3`，成功隔离 `IllegalInstruction` 与 `StoreFault` 异常并继续执行后续应用，全部完成后触发 `All applications completed!` 并通过 SBI 关机，QEMU 退出码为 0。
