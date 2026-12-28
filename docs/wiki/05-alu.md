# 算术逻辑单元（ALU）

> 对应模块：`crates/alu/src/lib.rs`

ALU 是 CPU 的心脏——所有运算都发生在这里。它将七种运算设备组合在一起，通过 3 位操作码（op）选择执行哪一种。

## 七种运算设备

### 移位器（Shifter）

移位器不需要任何门电路——它只是将总线导线交叉连接。

- **右移（SHR）**：`0100 0010 → 0010 0001`，最低位（bit 0）移出到 Carry，Carry_in 填入最高位。
- **左移（SHL）**：`0100 0010 → 1000 0100`，最高位（bit 7）移出到 Carry，Carry_in 填入最低位。

![右移器](images/alu/shifter-right.jpg)

![移位器的总线画法](images/alu/shifter-right-bus.jpg)

### 非门器（Notter）

8 个 NOT 门，将每个位取反。`0110 1000 → 1001 0111`

### 与门器（Ander）

8 个 AND 门，对两个输入字节的每一位做 AND 运算。

### 或门器（Orer）

8 个 OR 门，对两个输入字节的每一位做 OR 运算。

### 异或门器（Xorer）+ 比较器（Comparator）

8 个 XOR 门，对两个输入字节的每一位做 XOR 运算。同时内嵌比较器：

- **Equal（E）**：所有位都相同 → 为高
- **A Larger（A）**：从最高位向下扫描，第一个不同的位上 A 为 1、B 为 0 → 为高

![ALU 内部结构](images/alu/alu-internal.jpg)

### 加法器（Adder）

8 位全加器，支持进位输入/输出。

## 操作码（Op Code）

| op（big-endian） | 操作 | 说明 |
|------------------|------|------|
| 000 | ADD | A + B |
| 001 | SHR | A 右移一位 |
| 010 | SHL | A 左移一位 |
| 011 | NOT | NOT A |
| 100 | AND | A AND B |
| 101 | OR  | A OR B |
| 110 | XOR | A XOR B |
| 111 | CMP | 比较 A 和 B（不输出到总线，仅输出标志位） |

![ALU 操作码](images/alu/alu-op-code.jpg)

## 标志位（Flags）

ALU 输出四个标志位：

- **Carry**：来自加法器或移位器的进位/移出位
- **Equal**：两个输入相等
- **A Larger**：输入 A 大于输入 B
- **Zero**：输出字节全为零

这些标志位会被保存到 CPU 的 FLAG 寄存器中，供 Jump If 指令使用。

## 结构

ALU 内部用 3×8 译码器将 op code 解码，每个译码器输出连接到一个使能器（EnablerN），只有被选中的运算结果能通过使能器到达输出总线。第七个译码器输出（CMP）不使能任何运算——此时总线输出为零，但比较器的 Equal 和 A Larger 标志仍然有效。

![ALU 与 CPU](images/alu/cpu-simplified.jpg)
