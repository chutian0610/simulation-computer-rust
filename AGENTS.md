# AGENTS.md — simulation-computer-rust

## 项目背景

本项目是《But How Do It Know? - The Basic Principles of Computers for Everyone》（J. Clark Scott 著）的 Rust 实现。目标是从 NAND 门电路开始，逐层搭建出书中描述的 8 位计算机（RAM + CPU），最终能够执行书中的指令集。

## 语言约定

- 所有对话使用中文。
- 代码注释和文档（doc comment、docs/wiki）优先使用英文（与现有代码风格保持一致），wiki 面向用户的原理介绍使用中文。

## 代码约定

- 项目使用 Cargo workspace，包含 6 个 crate（依赖自底向上）：
  - `crates/circuit` — 门电路、Wire、Potentials（`simulation_computer_circuit`）
  - `crates/instruction` — 指令解码（`simulation_computer_instruction`）
  - `crates/components` — 电子组件（依赖 circuit，`simulation_computer_components`）
  - `crates/clock` — 门级时钟（依赖 circuit + components，`simulation_computer_clock`）
  - `crates/alu` — 算术逻辑单元（依赖 circuit + components，`simulation_computer_alu`）
  - `crates/memory` — RAM 存储器（依赖 circuit + components，`simulation_computer_memory`）
  - `crates/stepper` — 步进器与 Memory Bit 链（依赖 circuit + components，`simulation_computer_stepper`）
  - `crates/cpu` — CPU 整合（依赖 alu + memory + stepper + instruction，`simulation_computer_cpu`）
- 所有电路组件实现 `crates/components/src/lib.rs` 中的 `Component` trait（`get_pin_count` / `set_pin_input` / `get_pin_output` / `update_state`）。
- `Potential = bool`，`true` 表示高电位（1），`false` 表示低电位（0）。
- 多位数据使用 `crates/circuit/src/lib.rs` 中的 `Potentials` 结构，注意区分 `little_endian` 和 `big_endian` 表示法。
- 每个组件必须提供 `#[cfg(test)] mod tests` 单元测试，覆盖默认状态和典型输入组合。
- 组件命名遵循书中的部件名称（如 `RegisterN`、`Bus1`、`ALU`、`RAM`、`Stepper`），便于与书对照。
- 新组件先在 `src/component/mod.rs` 中注册 `pub mod xxx;`，再创建文件。

## 书籍章节 → 模块映射

| 书籍章节 | 模块 | 状态 |
|---------|------|------|
| 门电路（NAND/AND/OR/NOT/XOR） | `crates/circuit/src/lib.rs` | ✅ 已完成 |
| 位（Memory Bit） | `crates/circuit/src/lib.rs`（Wire） | ✅ 已完成 |
| 半加器/全加器/多位加法器 | `crates/components/src/adder.rs` | ✅ 已完成 |
| 译码器（Decoder） | `crates/components/src/decoder.rs` | ✅ 已完成 |
| 多输入与/或门 | `crates/components/src/big_gates.rs` | ✅ 已完成 |
| 使能器（Enabler） | `crates/components/src/enabler.rs` | ✅ 已完成 |
| 编码器（Encoder） | `crates/components/src/encoder.rs` | ✅ 已完成 |
| 多路选择器（MUX） | `crates/components/src/mux.rs` | ✅ 已完成 |
| 寄存器（Register） | `crates/components/src/register.rs` | ✅ 已完成 |
| Bus 1 | `crates/components/src/bus1.rs` | ✅ 已完成 |
| ALU（移位器/非门器/与门器/或门器/异或门器/加法器/比较器） | `crates/alu/src/lib.rs` | ✅ 已完成 |
| RAM（256 字节） | `crates/memory/src/lib.rs` | ✅ 已完成 |
| 时钟（Clock） | `crates/clock/src/lib.rs` | ✅ 已完成 |
| 步进器（Stepper） | `crates/stepper/src/lib.rs` | ✅ 已完成 |
| 控制单元（Control Unit） | `crates/cpu/src/control_unit.rs` | ✅ 已完成 |
| CPU（整合） | `crates/cpu/src/cpu.rs` | ✅ 已完成 |
| 指令集 | `crates/instruction/src/lib.rs` | ✅ 已完成 |

## docs/wiki 约定

- wiki 放在 `docs/wiki/` 目录，按书的章节顺序编号（如 `01-bits-and-gates.md`）。
- wiki 内容是**原理介绍**（中文），解释书中每个部件的工作原理和设计思想。
- wiki 与代码模块一一对应：wiki 页面中应引用对应的 Rust 模块路径。
- blog 内容**不放入本仓库**。blog 从 wiki 内容产出后发布到外部 hugo-blog 项目。

## 测试与验证

- 运行 `cargo test` 验证所有单元测试通过。
- 新增组件后立即运行测试，不要批量积累多个组件后再统一测试。

## Git 约定

- 不主动 commit 或 push，除非用户明确要求。
- commit message 遵循 Conventional Commits 规范。
