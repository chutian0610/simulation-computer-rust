# 指令集

> 对应模块：`crates/instruction/src/lib.rs`

## 指令编码

书中使用 8 位指令编码。IR 的位编号从左（MSB，bit 0）到右（LSB，bit 7）。本项目使用标准位编号（bit 7 = MSB，bit 0 = LSB）。

## 指令分类

### ALU 指令（bit 7 = 1）

| bit 7 | bits 6-4 | bits 3-2 | bits 1-0 |
|-------|----------|----------|----------|
| 1     | ALU 操作码 | Reg A   | Reg B    |

操作码：000=ADD, 001=SHR, 010=SHL, 011=NOT, 100=AND, 101=OR, 110=XOR, 111=CMP

![ALU 指令编码](images/instructions/alu-instruction-code.jpg)

### 非 ALU 指令（bit 7 = 0）

| bits 7-4 | 类型 | bits 3-2 | bits 1-0 |
|----------|------|----------|----------|
| 0000 | LOAD | 地址寄存器 | 目标寄存器 |
| 0001 | STORE | 地址寄存器 | 源寄存器 |
| 0010 | DATA（双字节） | 未使用 | 目标寄存器 |
| 0011 | JR | 未使用 | 地址寄存器 |
| 0100 | JMP（双字节） | 未使用 | 未使用 |
| 0101 | JUMP IF（双字节） | 标志掩码 | 标志掩码 |
| 0110 | CLR FLAGS | 未使用 | 未使用 |
| 0111 | I/O | I/O 地址 | 寄存器 |

## JUMP IF 标志掩码

bits 3-0 分别对应四个标志位：

| bit 3 | bit 2 | bit 1 | bit 0 |
|-------|-------|-------|-------|
| Carry | A Larger | Equal | Zero |

当掩码中任何一个标志位为 1 且对应的 ALU 标志也为 1 时，跳转发生。

## 指令周期

每条指令通过 7 个步骤执行：

1. **步骤 1**：IAR → MAR；ACC ← IAR + 1
2. **步骤 2**：RAM[MAR] → IR
3. **步骤 3**：ACC → IAR
4. **步骤 4-6**：执行指令（由 IR 内容决定）
5. **步骤 7**：重置步进器

DATA 和 JUMP IF 指令占用两个字节。取指阶段后 IAR 已经指向第二个字节，步骤 4 利用这一点访问数据字节，步骤 6 将 IAR 再加 1 跳过数据。
