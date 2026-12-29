# simulation-computer-rust

Rust 实现的《But How Do It Know? - The Basic Principles of Computers for Everyone》（J. Clark Scott 著）中的 8 位计算机。从 NAND 门电路开始，逐层搭建出 RAM + CPU，能够执行书中的指令集。

## 架构

Workspace 包含 6 个 crate，依赖关系自底向上：

```
crates/
  circuit/        # 门电路、Wire、Potentials（无内部依赖）
  instruction/    # 指令解码（无内部依赖）
  components/     # 加法器/寄存器等基础组件（依赖 circuit）
  clock/          # 门级时钟与 clk_e/clk_s（依赖 circuit + components）
  alu/            # ALU（依赖 circuit + components）
  memory/         # RAM 256 字节 + MAR（依赖 circuit + components）
  stepper/        # 门级步进器（依赖 circuit + components）
  cpu/            # 控制单元 + CPU（依赖 alu + memory + stepper + instruction）
```

## 使用示例

```rust
use simulation_computer_cpu::cpu::CPU;

let mut cpu = CPU::new();
let program = vec![
    0x20, 5,    // DATA R0 ← 5
    0x21, 3,    // DATA R1 ← 3
    0x81,       // ADD R0, R1 → R1 = 8
];
cpu.load_program(0, &program);
cpu.run_instructions(3);
assert_eq!(cpu.read_register(1), 8);
```

## 测试

```bash
cargo test
```

## 文档

原理介绍见 [`docs/wiki/`](docs/wiki/)。

## references

## ALU
- [INTEL_74181](https://en.wikipedia.org/wiki/74181)

## Computer Science

- [Crash Course Computer Science](https://www.bilibili.com/video/BV1EW411u7th?p=1)
- [But How Do It Know](http://buthowdoitknow.com/)
