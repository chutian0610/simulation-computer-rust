# 步进器（Stepper）

> 对应模块：`crates/stepper/src/lib.rs`，复用基础器件：`crates/components/src/memory_bit.rs`

## 作用

CPU 不能在一个时钟周期内完成一条完整指令。一次寄存器传输通常需要先打开源寄存器的 `enable`，让数据出现在总线上，再打开目标寄存器的 `set`，把总线上的数据保存下来。因此，控制单元需要一个能够按顺序产生控制时刻的部件。

步进器（Stepper）就是这个部件。它只有两个输入：

- `clk`：时钟信号；
- `reset`：重新开始一轮步骤的复位信号。

它的输出是 `Step 1`、`Step 2` …… `Step 7`。在正常运行时，这些输出按顺序出现，每个步骤对应一个时钟周期。

![步进器方框图](images/stepper/stepper-block.jpg)

## 原书中的实现机制

原书中的步进器不是一个计数器，也不是一个保存二进制数字的寄存器。它由一串 Memory Bit 组成；这些 Memory Bit 只用于制造一个沿链条移动的“高电位”。

### 1. 高电位沿 Memory Bit 链传播

把多个 Memory Bit 首尾相连：前一个 Memory Bit 的输出连接到后一个 Memory Bit 的数据输入。最前面的输入在正常情况下保持为高电位，因此高电位会在时钟作用下逐个进入这些 Memory Bit。

相邻 Memory Bit 的 `set` 输入交替接到 `clk` 和 `NOT(clk)`：

```text
M0.set ← NOT(clk)
M1.set ← clk
M2.set ← NOT(clk)
M3.set ← clk
       ...
```

假设所有 Memory Bit 初始都是 0：

1. `clk` 变高时，第一组 Memory Bit 不会立即改变；
2. `clk` 变低时，`NOT(clk)` 变高，高电位进入第一个 Memory Bit；
3. 下一次 `clk` 变高时，高电位进入第二个 Memory Bit；
4. 之后每个半周期，高电位继续向链尾移动一个 Memory Bit。

所以，完整的一个时钟周期会让高电位向前移动两个 Memory Bit。这里的“移动”并不是电流沿导线传播，而是相邻存储位在不同的 `set` 时刻依次捕获前一个存储位的状态。

![步进器的存储位链](images/stepper/stepper-memory-bits.jpg)

### 2. 从链上的边界产生步骤信号

链上的 Memory Bit 会在被置为 1 后保持为 1。步进器利用相邻边界之间的窗口来生成只持续一个时钟周期的步骤信号：

```text
Step N = 左侧边界 Memory Bit AND NOT(右侧边界 Memory Bit)
```

当左侧边界已经变成 1，而右侧边界仍是 0 时，`Step N` 为 1；右侧边界变成 1 后，`Step N` 立即变回 0。由于两个边界相隔两个 Memory Bit，这个窗口正好持续一个完整的 `clk` 周期。

`Step 1` 是一个特殊情况：它由第二个边界的反相信号产生。因此，步进器刚开始时所有 Memory Bit 都是 0，`Step 1` 会先保持为高；当高电位传播到第二个边界后，`Step 1` 结束，后续步骤依次出现。

![步进器时序](images/stepper/stepper-timing.jpg)

### 3. 复位链条

如果没有复位，高电位会一直向链尾传播，所有 Memory Bit 最终都会变成 1，步进器也就不再产生新的步骤。

`reset` 同时做两件事：

1. 把第一个 Memory Bit 的输入强制为 0；
2. 暂时打开所有 Memory Bit 的 `set` 输入，让这个 0 快速沿整条链传播。

这样，整条链会被清为 0，步进器重新回到 `Step 1`。`reset` 还会与 `Step 1` 做 OR，使 `Step 1` 在复位期间立即有效，而不必等待清零传播完成。

在本书的最终 CPU 中，`Step 7` 连接到 `reset`。因此当第 7 步出现时，步进器会自动开始复位。第 7 步只是复位过渡，不会持续完整的时钟周期，也不用于执行总线数据传输；真正的控制动作都安排在步骤 1–6。

## 与时钟的配合

步进器使用原始的 `clk` 推进步骤，但寄存器传输还要使用时钟派生出的两个信号：

| 信号 | 用途 |
|------|------|
| `clk_e` | 在时钟周期的前半段打开源寄存器的 `enable` |
| `clk_s` | 在时钟周期的后半段打开目标寄存器的 `set` |

控制单元把某个步骤信号与具体的寄存器控制信号相与，再分别与 `clk_e` 或 `clk_s` 相与：

```text
源寄存器 enable = Step N AND 该寄存器的选择信号 AND clk_e
目标寄存器 set = Step N AND 该寄存器的选择信号 AND clk_s
```

因此，源寄存器先把数据放到总线上，目标寄存器随后才捕获数据。这也是步进器输出“步骤窗口”、而不是直接充当寄存器控制信号的原因。

## 七步指令周期

本项目沿用原书的七步指令周期：

| 步骤 | 阶段 | 作用 |
|------|------|------|
| 1 | 取指 | `IAR → MAR`，同时用 ALU 计算 `IAR + 1` 到 `ACC` |
| 2 | 取指 | `RAM[MAR] → IR` |
| 3 | 取指 | `ACC → IAR`，使 IAR 指向下一字节 |
| 4 | 执行 | 由 `IR` 决定，例如 `Reg B → TMP` |
| 5 | 执行 | 由 `IR` 决定，例如 `Reg A → ALU → ACC` |
| 6 | 执行 | 由 `IR` 决定，例如 `ACC → Reg B` |
| 7 | 复位过渡 | 触发步进器复位，重新开始步骤 1 |

步骤 1–3 对所有指令相同。步骤 4–6 是执行阶段，由控制单元将当前 `IR` 的内容与当前步骤信号组合成具体的 `enable`、`set`、RAM 和 ALU 控制信号。

例如，`ADD R0, R1 → R1` 的执行阶段是：

```text
步骤 4: R1 → TMP
步骤 5: R0 → ALU，ALU 选择 ADD，结果 → ACC
步骤 6: ACC → R1
步骤 7: Stepper reset
```

## 本项目的实现

`crates/stepper/src/lib.rs` 保留了原书的外部语义：有 7 个步骤，当前步骤可以前进、回到步骤 1，并可通过 `reset()` 主动复位。它复用 `crates/components/src/memory_bit.rs` 中由四个 NAND 门构成的单 bit 存储单元。

当前 Rust 实现仍是离散事件模拟，而不是连续电路仿真：`Stepper::tick()` 推进两个时钟半周期，Memory Bit 链据此传播；CPU 的 `step()` 直接推进一个完整步骤，控制单元再根据步骤号生成 `ControlSignals`。因此，Memory Bit 链和步骤译码已经按原书结构实现，但物理时钟的延迟和电平传播仍被抽象掉了。

因此，项目现在同时具备原书步进器的主要门级结构和 CPU 所需的时序行为；与原书仍有差异的部分主要是时钟延迟和连续电路传播的模拟精度。
