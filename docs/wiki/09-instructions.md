# 指令集与标志位

> 对应模块：`crates/instruction/src/lib.rs`、`crates/cpu/src/control_unit.rs`

## 位编号

书中把 IR 的 8 个位从左到右编成 **0 到 7**（最左边是最高位，也是 bit 0）。
本项目的代码用标准编号（bit 7 = 最高位），两者的换算固定如下：

| 书的编号 | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|---|
| 标准编号 | 7 | 6 | 5 | 4 | 3 | 2 | 1 | 0 |

下文除特别说明外一律用**书的编号**。

## 九类指令

256 个码要分给九类指令。分类的关键在 bit 0：**bit 0 为 1 就是 ALU 指令，为 0 就用 bit 1–3 区分其余八类**。

| 类型 | bit 0–3 | bit 4–5 | bit 6–7 | 长度 |
|---|---|---|---|---|
| ALU 运算 | `1xxx` | Reg A（第一个操作数） | Reg B（第二个操作数兼结果） | 1 字节 |
| LOAD | `0000` | 地址寄存器 | 目标寄存器 | 1 字节 |
| STORE | `0001` | 地址寄存器 | 源寄存器 | 1 字节 |
| DATA | `0010` | 未用 | 目标寄存器 | 2 字节 |
| JR（跳转寄存器） | `0011` | 未用 | 地址寄存器 | 1 字节 |
| JMP（跳转） | `0100` | 未用 | 未用 | 2 字节 |
| JUMP IF（条件跳转） | `0101` | 标志掩码（4 位） | 标志掩码（4 位） | 2 字节 |
| CLR FLAGS | `0110` | 未用 | 未用 | 1 字节 |
| I/O | `0111` | 操作类型 | 寄存器 | 1 字节 |

ALU 指令的 bit 1–3 是操作码：000=ADD、001=SHR、010=SHL、011=NOT、100=AND、101=OR、110=XOR、111=CMP。

![ALU 指令编码](images/instructions/alu-instruction-code.jpg)

![LOAD / STORE 编码](images/instructions/load-store-code.jpg)

![DATA 编码](images/instructions/data-code.jpg)

![跳转寄存器编码](images/instructions/jump-register-code.jpg)

![跳转编码](images/instructions/jump-code.jpg)

![条件跳转编码](images/instructions/jump-if-code.jpg)

![清标志编码](images/instructions/clear-flags-code.jpg)

## 控制单元怎么译

译码全部靠两级门电路：

1. **bit 0 一分为二**：一路直接进 ALU 指令的接线，另一路先过 NOT 门。NOT 门输出为 1，说明"不是 ALU 指令"。
2. **bit 1–3 进 3×8 译码器**：八个输出各接一个与门，与门的另一端接那个 NOT 门。于是 ALU 指令时八路全被压住，非 ALU 指令时只有对应那一路放行。

寄存器编号则各用一只 **2×4 译码器**：Reg A 用 bit 4–5，Reg B 用 bit 6–7。
译码器的八路输出各接一个与门，再与步进器的步号、`clk_e` / `clk_s` 相与，最后汇到寄存器的 set / enable 上。
Reg A 与 Reg B 两组输出最后还要先 OR 起来再进 enable 位——同一时刻只能有一个源上总线。

## 各指令的接线

取指永远占前三步（IAR → MAR → RAM → IR → ACC → IAR），后三步按指令类型分支。

| 指令 | 步骤 4 | 步骤 5 | 步骤 6 |
|---|---|---|---|
| ALU | Reg B → TMP | Reg A 上总线，操作码 → ALU，结果 → ACC，标志 → Flags | ACC → Reg B（CMP 跳过） |
| LOAD | 地址寄存器 → MAR | RAM → 目标寄存器 | 无 |
| STORE | 地址寄存器 → MAR | 源寄存器 → RAM | 无 |
| DATA | IAR → MAR，并算 IAR+1 进 ACC | RAM → 目标寄存器 | ACC → IAR（跳过数据字节） |
| JR | 地址寄存器 → IAR | 无 | 无 |
| JMP | IAR → MAR | RAM 的第二个字节 → IAR | 无 |
| JUMP IF | IAR → MAR，并算 IAR+1 进 ACC | ACC → IAR（不跳时的下一条） | 条件成立则第二个字节 → IAR |
| CLR FLAGS | 不上总线，Bus 1 → ALU，算 0+1 | 把标志写进 Flags | 无 |

ALU 指令的接线细节：IR 的 bit 0 与步 4/5/6 相与，得到三根控制线；
bit 1–3 与步 5 相与得到 ALU 的三根 `op` 线；CMP（操作码 111）额外接一个 NOT，让步骤 6 不动作。

![ALU 指令的接线](images/instructions/alu-instruction-wiring.jpg)

## 标志位与第三个伟大发明

ALU 一直输出四个标志，但只有 ALU 指令的第 5 步才有效，其余时候总线上都是垃圾。
所以需要一只 **FLAG 寄存器**（Flags），在 ALU 指令第 5 步被写入，一直保持到下一次 ALU 指令。

四个标志位：

| 标志 | 含义 |
|---|---|
| C（Carry） | 加法溢出或移位掉出位 |
| A（A Larger） | ALU 的 A 输入大于 B 输入 |
| E（Equal） | A 输入等于 B 输入 |
| Z（Zero） | ALU 输出全 0 |

JUMP IF 用它的低四位（掩码）选择要测哪几个标志：**掩码里任一标志为 1 且对应标志位也为 1，就跳转**。
掩码四位从左到右分别是 C、A、E、Z（换算成标准编号是 bit 7=C、bit 6=A、bit 5=E、bit 4=Z）。
四位全 0 的组合没有意义——它永远不会跳。

![条件跳转的接线](images/instructions/jump-if-wiring.jpg)

## CLEAR FLAGS 的小把戏

加法和移位会把 carry 标志置 1，而 carry 又是下一次运算的输入，于是 2+2 可能算出 5。
书里的解法是一条专门清标志的指令，绕得很巧妙：

- 什么都不上总线，ALU 的 A 输入就是全 0
- 打开 Bus 1，ALU 的 B 输入是 1
- 不送操作码，ALU 停在 ADD 模式
- 于是 ALU 算出 0+1（若 carry in 为 1 则是 2）：没有进位输出、结果不为 0、且 B 大于 A
- 四个标志因此全是 0，把它们写进 FLAG 寄存器就等于清空

![完整的 CPU](images/instructions/cpu-with-flags.jpg)

## 汇编助记

书里给指令码配了一套助记符，这套助记符就是一门汇编语言：

| 助记 | 含义 |
|---|---|
| `ADD RA,RB` | RA 加 RB，结果写回 RB |
| `LD RA,RB` | 从 RA 指向的 RAM 地址把字节装进 RB |
| `ST RA,RB` | 把 RB 存到 RA 指向的 RAM 地址 |
| `DATA RB,n` | 把下一字节 n 装进 RB |
| `JR RB` | 跳到 RB 里的地址 |
| `J addr` | 跳到 addr |
| `J C/A/E/Z addr` | 对应标志成立时跳到 addr |
| `CLF` | 清标志 |

写程序时用助记符，写完再翻译成指令码放进 RAM——这条"翻译"的路，就是后来的编译器。
