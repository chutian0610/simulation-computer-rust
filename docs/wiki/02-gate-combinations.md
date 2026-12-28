# 门电路组合

> 对应模块：`crates/components/src/`

复杂门电路的重要设计思想：**用小电路组合成大电路**（Design small circuits to be used in a bigger circuit）。

## 加法器（Adder）

### 半加器

两个位相加：和（Sum）= A XOR B，进位（Carry）= A AND B。

![半加器](images/gates/half-adder.jpg)

### 全加器

三个位相加（含进位输入）：由两个半加器和一个 OR 门组合而成。

![全加器](images/gates/full-adder.jpg)

### 多位加法器

书中有两种实现：

- **行波进位加法器**（Ripple Carry Adder）：每个全加器的进位输出连接到下一个全加器的进位输入，进位像波浪一样逐级传递。
- **超前进位加法器**（Look-Ahead Carry Adder）：提前计算进位信号，减少延迟。

![多位加法器](images/gates/adder-bus.jpg)

对应模块：`crates/components/src/adder.rs`

## 译码器（Decoder）

译码器将 n 个输入映射到 2^n 个输出，**任何时刻恰好有一个输出为高**。它用于：

- RAM 地址选择
- ALU 操作选择
- 控制单元中的寄存器选择

![1-2 译码器](images/gates/decoder-1x2.jpg)

![4-16 译码器](images/gates/decoder-4x16.jpg)

对应模块：`crates/components/src/decoder.rs`（`Decoder1_2`、`Decoder2_4`、`Decoder3_8`）

## 使能器（Enabler）

使能器有一个额外的开关位（switcher）。当开关为高时，输出等于输入；当开关为低时，输出全为低。它用于控制数据是否通过某个通路。

对应模块：`crates/components/src/enabler.rs`

## 多路选择器（MUX）

多路选择器根据选择信号（select）从多个输入中选择一个输出。本项目实现了 `MuxN`，支持从两个 n 位输入中选择。

对应模块：`crates/components/src/mux.rs`
