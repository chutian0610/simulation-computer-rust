# 随机存储器（RAM）

> 对应模块：`crates/memory/src/lib.rs`

## 结构

书中的 RAM 由 256 个 8 位寄存器组成，排列成 16×16 的网格。选择某个地址需要两个 4×16 译码器：

- 高 4 位 → 行译码器 → 选择 16 行中的一行
- 低 4 位 → 列译码器 → 选择 16 列中的一列

行和列的交叉点确定唯一选中的存储寄存器。每个交叉点有 3 个 AND 门：

1. 行信号 AND 列信号 → 选中信号
2. 选中信号 AND 全局 set → 该寄存器的 set
3. 选中信号 AND 全局 enable → 该寄存器的 enable

![RAM 网格](images/ram/ram-grid.jpg)

![放大的交叉点](images/ram/ram-cell-detail.jpg)

## MAR（Memory Address Register）

MAR 是一个 8 位寄存器，存储当前要访问的内存地址。当 `set_mar` 控制位触发时，总线上的数据被写入 MAR，RAM 内部的译码器立即选中对应的存储位置。

## 控制位

RAM 有三个控制位：

| 控制位 | 功能 |
|--------|------|
| `set_mar` | 将总线上的 8 位数据写入 MAR（选择地址） |
| `set_mem` | 高电平期间让选中的寄存器跟随总线，变低后锁存数据 |
| `enable` | 将 MAR 选中的存储位置的数据输出到总线 |

![简化的 RAM 与 MAR](images/ram/ram-simplified.jpg)

## 读写流程

### 写入

1. 将地址放到总线 → 触发 `set_mar`
2. 将数据放到总线 → 拉高 `set_mem`
3. 数据稳定后拉低 `set_mem`，选中的寄存器锁存数据

### 读取

1. 将地址放到总线 → 触发 `set_mar`
2. 触发 `enable` → 数据出现在总线上

![更大的 RAM](images/ram/ram-65536-grid.jpg)

## 本项目的实现说明

本项目现在按书中的结构实现：`RAM` 内部包含一个 8 位 MAR、两个 `Decoder4_16`、256 个 `RegisterN`，以及每个存储单元的选中、set、enable AND 门。读出的 256 个寄存器输出再通过 8 个 256 输入 OR 门汇总到输出总线。
