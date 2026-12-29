# But How Do It Know — 原理 Wiki

本 wiki 是《But How Do It Know? - The Basic Principles of Computers for Everyone》（J. Clark Scott 著）的中文原理介绍，按书的章节顺序组织。每个章节对应项目中的一个或多个 Rust 模块。

> blog 文章从 wiki 内容产出后发布到外部 hugo-blog 项目，不放入本仓库。

## 插图说明

`images/` 下的插图均从 `.book/But How Do It Know?` 原书 PDF 中提取，按章节归类并重新命名（原书为 J. Clark Scott 著，© 2009）。提取方式：

```bash
pdfimages -all -p ".book/But How Do It Know - The Basic Principles of Computers for Everyone.pdf" docs/wiki/images/raw/img
```

图片仅用于技术说明与教学目的，版权归原作者所有。

## 目录

| 章节 | 主题 | 对应模块 | 状态 |
|------|------|----------|------|
| [01](01-bits-and-gates.md) | 位与门电路 | `crates/circuit/src/lib.rs` | ✅ |
| [02](02-gate-combinations.md) | 门电路组合（加法器/译码器/使能器/MUX） | `crates/components/src/` | ✅ |
| [03](03-register-and-bus.md) | 寄存器与总线 | `crates/components/src/register.rs`, `bus1.rs` | ✅ |
| [04](04-ram.md) | 随机存储器（RAM） | `crates/memory/src/lib.rs` | ✅ |
| [05](05-alu.md) | 算术逻辑单元（ALU） | `crates/alu/src/lib.rs` | ✅ |
| [06](06-clock.md) | 时钟 | `crates/clock/src/lib.rs` | ✅ |
| [07](07-stepper.md) | 步进器 | `crates/stepper/src/lib.rs` | ✅ |
| [08](08-control-unit.md) | 控制单元 | `crates/cpu/src/control_unit.rs` | ✅ |
| [09](09-instructions.md) | 指令集与标志位 | `crates/instruction/src/lib.rs`、`crates/cpu/src/control_unit.rs` | ✅ |
| [10](10-io.md) | 输入输出（I/O） | `crates/cpu/src/cpu.rs`（I/O 部分） | ⬜ |
