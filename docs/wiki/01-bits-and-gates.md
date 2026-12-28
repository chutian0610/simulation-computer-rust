# 位与门电路

> 对应模块：`crates/circuit/src/lib.rs`

## 位（Bit）

计算机最基本的单位是**位（bit）**。一个位只有两种状态：开（1/true）或关（0/false）。在电路中，这对应一根导线上的高电位或低电位。

在本项目中，`Potential = bool` 就是这个抽象：`true` 表示高电位，`false` 表示低电位。`Wire` 结构体模拟了一根导线——它存储一个 `Potential` 值，可以被外部输入覆写，也可以被读取。

## 门电路（Gates）

门电路接收一个或多个位的输入，产生一个位的输出。所有门电路都可以用最基础的 **NAND 门**构建。

![NAND 门](images/gates/nand-gate.jpg)

### NAND 门

NAND（Not-AND）是最基础的门：只有当两个输入**都**为高时，输出才为低。

| A | B | NAND |
|---|---|------|
| 0 | 0 | 1    |
| 0 | 1 | 1    |
| 1 | 0 | 1    |
| 1 | 1 | 0    |

![NAND 真值表](images/gates/nand-truth-table.jpg)

### AND、OR、NOT、XOR

从 NAND 门可以组合出其他所有门：

- **NOT**：将 NAND 的两个输入接在一起 → 输出 = NOT(A)
- **AND**：NAND + NOT → 输出 = A AND B
- **OR**：两个 NOT + NAND → 输出 = A OR B
- **XOR**：五个 NAND 门组合 → 输出 = A XOR B（仅当输入不同时为高）

![NOT 门](images/gates/not-gate.jpg)

![AND 门](images/gates/and-gate.jpg)

![OR 门](images/gates/or-gate.jpg)

![XOR 门](images/gates/xor-gate.jpg)

在书中，一旦用 NAND 门构建了这些基础门电路，后续所有组件都用 AND、OR、NOT、XOR 来描述，而不再直接提及 NAND。

## Wire 模拟

本项目用 `Wire` 结构体模拟导线。`Wire` 不是主动的——它只是保存一个 `Potential` 值。门电路的输入输出都通过 `Wire` 连接：

```rust
let mut and_gate = ANDGate::default();
and_gate.input(&true, &false);
assert_eq!(and_gate.output(), false);
```
