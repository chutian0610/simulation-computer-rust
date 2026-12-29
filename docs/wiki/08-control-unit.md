# 控制单元（Control Unit）

> 对应模块：`crates/cpu/src/control_unit.rs`

## 原理

控制单元是 CPU 的"指挥中心"。它根据两个输入决定当前应该打开哪些控制位：

1. **IR（指令寄存器）的内容** — 告诉控制单元要执行什么操作
2. **步进器的当前步骤** — 告诉控制单元现在处于指令周期的哪个阶段

控制单元的输出是一组 enable/set 信号，分别连接到：

- 所有寄存器的 enable 和 set
- RAM 的 set_mar、set_mem、enable
- ALU 的 3 位操作码
- Bus1 的 enable

![控制单元的接线板](images/control/control-section-start.jpg)

## 取指阶段（步骤 1-3）

这三步对所有指令都相同：

```
步骤 1: enable IAR → bus；set MAR ← bus；enable Bus1 → ALU B 输入；set ACC ← ALU 结果（IAR+1）
步骤 2: enable RAM → bus；set IR ← bus
步骤 3: enable ACC → bus；set IAR ← bus
```

步骤 1 巧妙地利用了 ALU 的加法功能来同时计算 IAR+1，步骤 3 将结果写回 IAR。

## 执行阶段（步骤 4-6）

这三步的行为由 IR 的内容决定。例如，ALU 指令（bit 7 = 1）的执行步骤：

```
步骤 4: enable RegB → bus；set TMP ← bus
步骤 5: enable RegA → bus；set ALU op ← IR bits 4-6；set ACC ← ALU 结果；set FLAG
步骤 6: enable ACC → bus；set RegB ← bus（CMP 指令跳过此步）
```

## 本项目的实现

书中用大量 AND/OR 门和译码器将 IR 位与步进器信号组合。本项目的 `ControlUnit` 先用译码器把 IR 的操作码、RegA、RegB 和当前步骤变成 one-hot 信号，再用 AND/OR 门组合成 `ControlSignals`。CPU 每个周期都驱动这个控制单元，而不是在 CPU 中用指令类型 `match` 直接选择动作。

`generate_signals()` 仍保留为兼容入口：它只是创建并驱动一个 `ControlUnit`，实际信号仍由同一套门级网络产生。
