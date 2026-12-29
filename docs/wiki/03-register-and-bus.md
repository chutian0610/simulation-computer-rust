# 寄存器与总线

> 对应模块：`crates/components/src/register.rs`、`crates/components/src/bus1.rs`

## 寄存器（Register）

寄存器是 CPU 中存储字节数据的基本单元。一个 n 位寄存器由 n 个存储位组成。

### 控制位

每个寄存器有两个控制位：

- **Set（s）**：当 set 为高时，存储位跟随输入；当 set 变低时，锁住刚才的输入值。
- **Enable（e）**：当 enable 为高时，存储的数据输出到输出端口；为低时输出全零。

这种设计使得多个寄存器可以共享同一条总线——同一时刻只有一个寄存器的 enable 为高，它的数据就可以被送到总线上。

![寄存器](images/register/register-set-bit.jpg)

![寄存器的两种画法](images/register/register-boxes.jpg)

对应模块：`crates/components/src/register.rs` 中的 `RegisterN`

## 总线（Bus）

总线是一组共享的导线（书中为 8 根，对应一个字节）。所有寄存器的输入和输出都连接到总线。

### 数据传输过程

1. 打开源寄存器的 **enable** 位 → 数据出现在总线上
2. 打开目标寄存器的 **set** 位 → 存储位跟随总线数据
3. 关闭 set 位锁住数据，再关闭 enable 位 → 传输完成

总线的核心规则：**同一时刻只能有一个寄存器的 enable 为高**（否则会发生数据冲突）。

![总线与多个寄存器](images/register/bus-with-registers.jpg)

![通过总线复制数据](images/register/bus-copy.jpg)

### Bus 1

Bus 1 是一个特殊部件：当使能时，它在总线上放置二进制数 `00000001`。它主要用于：

- 每次取指令后对 IAR（指令地址寄存器）加 1
- 清除标志位指令

对应模块：`crates/components/src/bus1.rs` 中的 `Bus1`
