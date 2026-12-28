# 时钟（Clock）

> 对应模块：`crates/components/src/clock.rs`

## 原理

书中的时钟由一个 NOT 门构建——把 NOT 门的输出接回它自己的输入。如果输出为高，NOT 门会将其变为低，然后又变回高，如此往复。

这个简单的电路产生了计算机的心跳：一个以固定频率在高/低之间交替的信号。整个 CPU 中所有的数据传输都由这个信号控制节奏。

![NOT 门自反馈构成时钟](images/clock/clock-not-feedback.jpg)

## 时序信号

从原始时钟信号（clk），可以派生出两个重要的时序信号：

| 信号 | 作用 | 时序 |
|------|------|------|
| `clk_e`（clock enable） | 控制源寄存器的 enable 位 | 在周期前半段为高 |
| `clk_s`（clock set） | 控制目标寄存器的 set 位 | 在周期后半段为高 |

这两种信号的时序保证了数据传输的正确顺序：

1. **enable 先打开** → 源寄存器的数据出现在总线上
2. **set 后打开并关闭** → 目标寄存器捕获总线上的数据
3. **enable 关闭** → 数据传输完成

如果 set 在 enable 之前关闭，寄存器可能捕获到不稳定的数据。clk_e 和 clk_s 的时序设计正是为了避免这个问题。

![由 clk 和延迟 clk_d 产生 clk_e / clk_s](images/clock/clk-e-clk-s-gates.jpg)

![clk_e 与 clk_s 的波形](images/clock/clk-e-clk-s-waveform.jpg)

## 本项目的实现

书中用 NOT 门 + 延迟线构建时钟。本项目用 `Clock` 结构体模拟——每次调用 `tick()` 状态翻转一次，`cycle()` 完成一个完整的开/关周期。`clk_e()` 和 `clk_s()` 返回互补的信号。

![时钟方框图](images/clock/clock-block.jpg)
