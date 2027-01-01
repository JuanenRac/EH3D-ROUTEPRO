<!-- =============================================================================
EH3D-ROUTEPRO
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-ROUTEPRO banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-ROUTEPRO
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | 🇨🇳 <b>中文</b> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### 用 Rust 跨平台重新实现 Bungard CCD 机器经典 DOS 软件的铣削流程，输入为 HP-GL 绘图文件，提供类似原版的文本模式界面，支持八种语言

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.3.5-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**诚实性核对 - 今天真正能运行的内容：** 一个带 80x25 文本模式界面的 Rust 程序，读取 HP-GL `.PLT` 绘图文件、刀具表和机器配置，规划多遍铣削路径（快速移动、下刀、切削、抬刀），然后**在模拟器上**（默认）运行；若机器文件指定，则通过电脑串口、USB 串口适配器或 EH3D-NODE-BUNGARD **在真实机器上**运行。电脑上运行 250 项测试。它与 EH3D-DRILLPRO 共用的串口协议已在一台真实的 Bungard CCD MTC 上试过（三轴回参考点和每个轴的运动）；**也在一台 Bungard CCD 机器上运行过一个完整的铣削作业**。主轴、吸尘器、换刀、每毫米步数（只与原版配置核对过）以及其他任何内容，都不宣称已经测试过。 默认显示 MS-DOS 程序的经典界面，已逐个单元格与原版核对；`--modern` 启动菜单式界面。 可用键盘和鼠标操作，窗口可最大化（画面从 640x400 缩放到 1080p 及更大），配置文件和刀具表可在对话框中编辑并保存，“关于”按钮列出 Bungard CCD 和 CCD/2 机型（支持 MTC 和 ATC）。 控制台版本（`routepro-console`）在终端中显示同样的界面，支持键盘和鼠标，不需要窗口系统（SSH、文本控制台、旧电脑）。 每个版本的软件包都带有逐行解释的基本配置，以及从方形到十万个点的 `examples` 文件夹。在 ATC 机型上，铣削任务会从机器文件中的刀架取刀并自行换刀；这依据计划和模拟器实现，尚未在真实机器上运行。

---

> **安全（safety）与信息安全现状：** 本程序不是安全系统。使用真实连接（机器文件中的 `connection`）时，**“开始”会让机器动起来**：先取下刀具，一只手放在机器电源开关上，并随时准备按 `Esc`（经典界面在作业运行时要按两次：第一次只会在当前路径结束处暂停）。它会停止作业并关闭步进驱动器：使用串口时立即生效；使用 USB 适配器或节点时，已经发出的那段运动仍会执行完，可能是数秒的铣削。限位开关由机器自己的控制单元监视（它会在开关处自行停住轴）；本软件没有自己的紧急停止，错误的步进字节或速度可能使刀具撞向工件或工作台，或使电机失步。协议层在被解锁之前拒绝移动任何东西，而程序一连接就会解锁它：机器文件中的真实连接就是操作者声明机器已准备好。协议的依据是在模拟器中运行原始程序所录下的记录（golden 测试），在真实机器上，只有回参考点、每个轴的运动和一个完整的铣削作业宣称试过。本项目是独立的：它不是 Bungard Elektronik 制造、认可或支持的，产品名称只是用来说明它面向哪些文件格式和机器。

## 📋 速览

| | |
|---|---|
| 版本 | `0.3.5` |
| 成熟度 | 脚手架 |
| 测试 | 250 |
| 技术栈 | Rust |
| 真实硬件 | 是，在 Bungard CCD MTC 上：回参考点、每个轴的运动和一个完整作业。主轴、吸尘器、换刀和每毫米步数不宣称已测试。没有机器文件时在模拟器上运行 |

**跳转到：** [概述](#-概述) · [架构](#-架构) · [快速开始](#-快速开始) · [测试](#-测试) · [结构](#-仓库结构) · [相关项目](#-相关项目)

## 🚦 项目状态

每一行是本仓库的一个部分，灯号表示它今天做到了哪一步。内容依据仓库能够展示的证据（测试、构建、运行），而不是计划。

🟢 已完成并验证 · 🟡 可用，有已知限制 · 🟠 部分完成或尚未验证 · 🔴 未完成或不可用

| 领域 | 状态 | 在这里的含义 |
|---|---|---|
| 软件 | 🟡 | 带 80x25 文本界面的 Rust 程序读取 HP-GL 绘图文件、刀具表和机器文件，规划多遍铣削路径，并在模拟器上运行；机器文件指定时则在真实机器上运行。它需要 EH3D-DRILLPRO 的文件夹放在旁边。 |
| 测试 | 🟡 | 250 项测试通过（`cargo test --workspace`）：HP-GL 读取器、路径规划和八种语言的界面；协议由 EH3D-DRILLPRO 的测试覆盖。 |
| HP-GL 读取器 | 🟡 | 只理解 `IN`、`SP`、`PU`、`PD`、`PA` 和 `PR`；其他命令只计数并忽略，不会导致失败。只用为测试编写的小型样例文件验证过。 |
| 路径规划 | 🟡 | 每条路径在每一遍都变成快速移动、下刀、切削和抬刀，深度平均分配，刀具最后总是回到表面；只在测试和模拟器上验证过。 |
| 真实硬件 | 🟠 | 与 EH3D-DRILLPRO 共用的串口协议在一台 Bungard CCD MTC 上试过（参考点回零和每个轴的移动），并且在 Bungard CCD 机器上运行过一个完整的铣削作业。主轴、吸尘器、换刀、每毫米步数以及其他任何内容都不宣称已测试。 |
| 使用安全 | 🟡 | 按 `Esc`（经典界面按两次）可停止作业并关闭步进驱动器：串口上在极短时间内生效，USB 适配器或节点上可能要再铣削数秒，限位开关由机器自己的控制单元监视；软件本身没有急停。 |
| 服务器连接 | 🟠 | 设置 `connection = server` 后，程序把作业发给 EH3D-SERVER 并跟踪进度；这条路径只在模拟器上跑过。 |
| 现成安装包 | 🟡 | 首个发布版本带有 Windows、Linux 和 macOS（Apple 芯片与 Intel）的安装包，各附 SHA-256，由发布工作流构建。 |
| 文档 | 🟡 | 八种语言的 README 和标明仍属假设之处的协议说明；机器文件指南在 EH3D-DRILLPRO 中。 |

## 🎯 概述

* **文件读取器**：HP-GL `.PLT` 绘图文件（`IN`、`SP`、`PU`、`PD`、`PA`、`PR`；其他命令只计数并忽略，绝不致命）、刀具表 `ROUTEPRO.RTD`（深度、走刀次数、XY 与 Z 的进给速度、主轴转速）和机器配置 `ROUTEPRO.RCF`。
* **路径规划器**：每条路径先快速移动到起点，然后每次走刀都是下刀、沿路径切削、抬刀；深度在各次走刀之间平均分配，刀具最终总是回到表面。
* **界面**：80x25 的文本模式屏幕，带有 CGA 颜色、菜单、文件对话框和孔的矢量视图，显示在一个窗口中。支持英语、西班牙语、意大利语、德语、法语、葡萄牙语、中文和日语：可在菜单中选择语言，或用 `--lang` 启动。
* **机器协议**（`protocol/`，crate `eh3d-routepro-protocol`）：重新导出 EH3D-DRILLPRO 的协议库（字节传输、运动规划、安全闸），并增加铣削计划。
* **模拟器**：整个作业无需硬件即可运行到结束；测试使用它。
* **机器**：控制单元通过串口连接、使用过 DOS 软件 4.6 的机器：Bungard CCD MTC 和 CCD/2 MTC（手动换刀；CCD/2 台面较小，325 x 270 mm）。台面尺寸等机器常数来自机器的配置文件。只在一台 CCD MTC 上试过，主轴（钻头）和吸尘器启动输出尚未试过。两种 ATC 型号（CCD ATC 和 CCD/2 ATC，自动换刀）也已涵盖，通过机器文件中的换刀器刀架；换刀依据原程序的录制数据，尚未在真实机器上运行。XL 型号及之后的机器带有自己的现代控制单元和软件，不在支持范围内。
* **机器文件**（`machine.cfg`，DRILLPRO 与 ROUTEPRO 共用）：作业如何到达机器（`demo` 模拟器，`rs232` 电脑自己的串口，`usb` USB 串口适配器，`node` 经网络的 EH3D-NODE-BUNGARD），并且每行一个值，记录在真实机器上调出的所有参数：搜索速度和加减速斜坡、校准跳、电机极限。
* **回参考点**：Z 先上升到限位开关，然后 X 和 Y，最后做一次柔和的校准跳。控制单元在 RI 线上报告“三轴全部到位”，程序监视这条线；机器已停在原点时，它跳过搜索，先让 X 和 Y 离开开关 10 mm，再重新搜索，从而现场看到它们到位。
* **平稳运动**：运动以一条连续数据流发出，字节位置携带时间（否则 USB 适配器会成批地交付字节），单独的 Z 运动逐字节发送，`Esc` 取消作业并关闭步进驱动器（串口上在一瞬间完成；USB 适配器或节点上会先执行完已经发出的那段运动）。
* **主轴**：默认使用控制单元自己的（锁存位，最高 60000 rpm）；在机器文件中设置 `spindle = node` 后，作业改为向 EH3D-NODE-BUNGARD 要求主轴（节点输出端的变频器，节点最大值以内的任意转速，任何停止时都会停转）。使用节点时，程序还会读取机器的指示灯，因此每个轴到达原点都能实时看到，无需在数据流中间读取原点线。
* **服务器连接**（机器文件中的 `connection = server`，配合 `server_address`、`server_token` 和 `server_machine`）：程序不再自己驱动机器，而是把作业发给 [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER)，由它按机器的常数规划、通过机器的节点执行，并告诉程序进展如何；程序照常显示进度并回答对话框，`Esc` 会停止服务器上的作业，关闭程序则不会停止它。
* **服务器为运行画面增加的内容：** 服务器上的作业会在进度下方显示服务器已限制的主轴超限项（机器的主轴开关为 `warn` 时；为 `reject` 时服务器会拒绝作业并说明原因），如果机器带有钻头节点，还会显示主轴转速和温度。
* **作业压缩包、Offset 窗口和模拟**：作业可以打包成 ZIP 压缩包（Select File 窗口可进入其中，`routepro JOB.ZIP` 会载入其中第一个铣削文件）；文件名旁的箭头列出 `*.PLT`、`*.ZIP` 和 `*.*` 模式；刀具窗口和配置窗口的 Load 按钮用于选择要载入的文件；在真实机器上，Offset 窗口会让机器回零、跟随窗口的每一次移动并再次回零；模拟作业所用的时间与机器实际所需相同。
* **提示音**：机器文件中的 `sound_finish` 和 `sound_tool_change` 分别可以是 off（默认）、`default`（程序自带的音调）或你自己的 WAV 文件路径；前者在作业自行结束时响起，后者在机器要求换刀时响起。
* **电路板图纸**：除 HP-GL 外，`.DXF` 图纸（直线、带圆弧的多段线、圆弧和圆）或 Gerber 板的外形层（`.GKO`、`.GM1`、`.GML`，或自称轮廓的 `.GBR`）会作为铣削路径载入；HP-GL 的圆弧、圆和缩放（`AA`、`AR`、`CI`、`SC`、`IP`）按配置中的弦角切成弦。
* **无法完整读取的绘图文件不被接受：** 坐标不是数字或缺少配对值时，会给出代码、行号和列号并拒绝该文件；若丢弃它，之后的坐标会错位配对，铣出另一条路径。
* **多台机器和工位**：当 `connection = server` 时，`routepro --machines` 列出服务器的所有机器，按工位分组，显示每台的状态、作业和就绪作业（服务器一次回答所有机器），`routepro --machine ID` 把本程序的作业发给该机器，而不是机器文件中的那台；各机器同时运行，每台一个作业。
* **服务器上的作业**：当 `connection = server` 时，作业用套件的客户端发送、启动和跟踪；屏幕统计服务器已铣完的路径，回答它的对话框，按 `Esc` 停止（从这里无法暂停）。`--server-status` 询问服务器的状态。除非机器文件要求，否则关闭；仅对模拟服务器做过测试。
* **在“配置”窗口中选择连接：** 下拉列表列出作业到达机器的五种方式（模拟器、串口、USB 适配器、EH3D 节点和 EH3D 服务器），下方显示每种方式所需的内容：端口、地址和令牌、服务器上的机器；所选内容会经过检查，用“确定”应用，并写入机器文件而不改动其其他行。
* **闪烁的光标：** 正在编辑的数字或文本字段的光标会闪烁（亮半秒、灭半秒），与其所遵循的界面一致。
* **拼板外轮廓的连接点与可继续的作业：** 拼板的闭合路径会在连接点处断开（每边几个、多宽、在哪里），铣刀在此抬起，板子在掰开前保持相连；作业可跳过已完成的路径，停止后能继续。
* **不平的工作台和语音提示：** 有了工作台高度图，切削会按 10 毫米一段跟随高度，使刀具从工作台一端到另一端在板上的深度保持一致（没有高度图则不变）；作业结束和请求刀具的声音可以是语音（`sound_finish = voice:es:f`），取自程序旁的 `voices` 文件夹，与 EH3D-DRILLPRO 相同。如果高度图会在路径上任一点使 Z 抬高或降低超过机器文件中的 `level_max_lift_mm`（默认 2 mm，范围 0.1 到 20），作业会在规划之前被拒绝，并指出该点。
* 作业可以暂停：在当前路径完成、刀具离开电路板后停住（菜单界面按 `P`，经典界面按 `Esc`，按 `Cont.` 继续）；机器文件中设置 `pause_spindle = stop` 时主轴也会停止。直接在机器上运行的作业会记录到数据文件夹的 `eh3d-jobs.log`（`job_log`，默认开启）。
* 在机器文件中给出 `cutter_mm`（铣刀直径，默认关闭）后，闭合外形沿线外侧切削，内部开口沿内侧切削；铣刀放不进、路径自相交叉或两个外形间距小于铣刀直径时拒绝作业。
* **启动前的摘要和空跑：** 作业移动真实机器之前，先在纸面上按控制器读取步进的方式跟随精确的计划，并用一个窗口显示作业的内容、所需时间、各轴行程范围，以及文件中可疑之处（作业极小或远离角落、大于工作台，或被不等于 1 的比例拉伸）；只有接受后作业才会开始。会使某个轴超出行程的计划会被拒绝（`dry_run = reject`，默认），或仅给出警告（`warn`）。由机器文件中的 `confirm_start`、`dry_run_margin_mm`、`sanity_tiny_mm` 和 `sanity_far_mm` 设置。测量和摘要来自 EH3D-COMMON 中的 `eh3d-summary`，因此每个程序给出的说法都一样。
* **演示与机器执行同一份计划：** 模拟运行的正是发送给真实机器的那些项目（回参考点、主轴、换刀对话、按刀具表和已测量台面的深度进行的切割），所以它显示的就是机器会做的事。作业窗口按步进所需时间显示已完成的部分、剩余时间以及已完成的路径，路径数来自计划本身携带的标记。
* **没有机器的纸上计划**（`routepro-plan FILE.PLT [--data DIR] [--lang CODE]`）：用与开始作业相同的路径、笔、刀库和机器文件算出作业会做什么，并打印路径、笔、计划步骤、被排除的路径、每个轴走到哪里、时间、作业检查以及与行程比较的结论。不连接也不发送任何东西。示例文件的计划保存在 `tests/golden/`，由测试比较，因此任何改变步骤、时间或检查的修改都会被发现。
* **套件项目（`.eh3d`）**（`src/eh3dfile.rs`）：`routepro-plan project info FILE.eh3d` 显示作业（分支 `manufacturing/`，即 `.eh3dproj` 包）的图层以及项目中保存的计划，计划过期时以代码 1 结束；`routepro-plan project plan FILE.eh3d [--layer NAME]` 为作业的每个外形层（或指定的那一层）制定计划，并附上该层的副本和来源分支的内容，只保存到分支 `routepro/`。窗口和终端版打开 `.eh3d` 文件时载入作业的第一个外形层，说明共有几层以及计划是否过期，按 `Ctrl+S` 保存该层的计划。不生成任何机器文件。仅用虚构文件做过无屏幕测试，尚无人试用。当保存计划会移除项目或其分支的签名时，界面会先询问（`Enter` 的回答是“否”），不同意则什么也不写。打开或在此写入之后又被其他程序保存过的项目不会被覆盖，即使是在等待确认期间保存的也一样：界面以八种语言说明情况，并可选择重新读取、将计划保存到另一名称的副本或关闭；`routepro-plan project plan` 同样会拒绝。
* **退出码**（`src/bin/routepro_plan.rs`）：`routepro-plan` 运行顺利时以 `0` 结束；检查未通过（项目中的计划已过期）或工作无法完成（文件不存在或无法读取）时以 `1` 结束；命令行用法错误（不存在的选项或命令、缺少值或值无效）时以 `2` 结束。哪项检查失败写在消息里，而不是写在代码里。`--machines` 是 EH3D-DRILLPRO 共用命令行的命令，沿用它的代码：机器文件无法读取或服务器没有回应时为 `1`，机器文件中没有可询问的服务器时为 `2`。

### 🆚 原版与本版本

原版是 Bungard 在 CCD 机器上铣削的闭源 MS-DOS 程序。本版本根据对原版行为的录制（它的屏幕、文件以及发送给控制单元的内容）重新编写，不含原版的任何代码。相同之处与不同之处如下：

| 方面 | 原版 (MS-DOS) | 本版本 |
|---|---|---|
| 电脑 | 只能是 MS-DOS 电脑（或模拟器） | Windows、Linux 和 macOS，32 位和 64 位；另有用于 SSH 和旧电脑的控制台版本 |
| 界面 | 80x25 文本模式 | 默认是同样的经典界面，已与原版逐格核对，支持鼠标，窗口可从 640x400 缩放到 1080p 及更大；`--modern` 提供菜单式界面，EH3D-BUNGARD-GUI 提供图形界面 |
| 语言 | 程序自带的语言 | 八种：英语、西班牙语、意大利语、德语、法语、葡萄牙语、中文和日语，可从菜单或用 `--lang` 切换 |
| 拼板 | 在工作台上复制板子 | 复制板子，拼板外轮廓可留连接点铣削（每边几个、多宽、在哪里），连接点在掰开之前固定各块板；中途中断的作业可以继续 |
| 与机器的连接 | 电脑串口连接控制单元 | 默认是模拟器；真机上可用串口、USB 串口适配器、通过网络的 EH3D-NODE-BUNGARD 或 EH3D-SERVER，在 Config 窗口的下拉列表中选择 |
| 新增 | 以上都没有 | 可运行整个作业的模拟器、作业结束和请求刀具的提示音、通过服务器同时管理多台机器、ZIP 作业压缩包、DXF 和 Gerber 轮廓、闪烁光标，以及每次改动都会运行的测试集 |
| 源码与许可 | 闭源、专有 | 开源（GPL-3.0-or-later），用 Rust 编写 |
| 成熟度 | 在真实机器上使用多年 | 年轻得多：参考回零和各轴运动在一台 Bungard CCD MTC 上试过，并且在 Bungard CCD 机器上运行过一个完整的铣削作业；主轴、吸尘器、换刀和每毫米步数不宣称已测试 |
* **八种语言：** 文本界面、菜单和对话框支持英语、西班牙语、意大利语、德语、法语、葡萄牙语（葡萄牙）、中文和日语，程序自己写出的故障信息也一样（系统或连接给出的细节按原样显示）。写着 `pt-br` 或 `fr-ca` 的设置文件按葡萄牙语或法语读取；写着程序以前有、现在没有的语言时以英语启动。

## 🧩 在 EH3D 中的角色

EH3D-ROUTEPRO 是 EH3D-DRILLPRO 的铣削姊妹项目，并通过路径依赖它：文件夹 `EH3D-DRILLPRO` 必须与本文件夹并列。它复用串行协议、屏幕和语言支持。它目前不依赖 EH3D 的其他仓库。 机器的文件（钻孔文件、HP-GL 文件、刀具表和机器配置）来自 EH3D-COMMON 的 crate `eh3d-bungard-formats`，它同样必须放在旁边。绘图文件由 EH3D-CORE-LIBS 的 crate `eh3d-parser-hpgl` 读取，它同样必须放在旁边。

## 🏛️ 架构

<p align="center">
  <img src="images/architecture.svg" alt="EH3D-ROUTEPRO 的架构：谁在使用、包含什么、依赖什么" width="100%">
</p>

本仓库各部分如何协作：谁在使用它、它包含什么、它依赖什么。图片由 `docs/architecture.json` 绘制，并与代码核对。

## 🖼️ 屏幕截图

<p align="center">
  <img src="images/screens/routepro-01-main.png" alt="经典程序的主屏幕" width="80%">
</p>

<p align="center"><em>经典铣削程序的主界面：比例、偏移和裁剪、绘图的矢量以及按钮。</em></p>

<p align="center">
  <img src="images/screens/routepro-02-tools.png" alt="刀具数据窗口" width="80%">
</p>

<p align="center"><em>刀具数据：每把刀具的深度、走刀次数、沿路径和下刀的进给以及主轴转速。</em></p>

<p align="center">
  <img src="images/screens/routepro-03-connection.png" alt="与机器的连接，以及连接方式的列表" width="80%">
</p>

<p align="center"><em>与机器的连接：在下拉列表中选择的方式及其所需内容（此处为 EH3D 服务器）。</em></p>

## 🚀 快速开始

需要稳定版的 Rust 工具链。

```bash
cargo build --release --features gui
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

用 `run.bat`（Windows）或 `./run.sh`（Linux 和 macOS）运行；两者都会在需要时先构建程序。两者都需要 Rust 和相邻的文件夹 `EH3D-DRILLPRO`：`run.bat [文件.PLT] [--lang en|es|it|de|fr|pt|zh|ja] [--data DIR] [--dump]`。`--data` 是存放 `ROUTEPRO.RTD` 和 `ROUTEPRO.RCF` 的文件夹（默认：`testdata/`），`--dump` 将屏幕以纯文本输出。按键：`Alt` 加高亮字母打开菜单，方向键移动，`Enter` 确认，`Esc` 返回；也可以点击菜单栏。中文和日文需要系统字体中有 CJK 字体。 `--connection FILE` 指向不同于默认的机器文件（Windows 上默认为 `%APPDATA%\EH3D\machine.cfg`，其他系统为 `~/.config/eh3d/machine.cfg`）；没有机器文件时程序在模拟器上运行。 `--modern` 启动菜单式界面，而不是经典界面。

## 🧪 测试

测试套件共有 250 个测试（`cargo test --workspace`）。它们检查 HP-GL 读取器、路径规划（多次走刀、下刀、切削和抬刀）、协议 crate 中的铣削计划、逐个字符单元核对的经典界面，以及八种语言的界面。复用的协议（字节、运动、安全门）在 EH3D-DRILLPRO 中测试。CI 还会运行 `cargo fmt --check` 和把警告当作错误的 `cargo clippy`，并由 `python -I tools/ci_validate.py` 检查清单、版本、变更日志和八个 README。

## 🏗️ 构建与发布

版本号位于 `Cargo.toml` 和 `eh3d.project.json` 中，每个版本在 [CHANGELOG.md](CHANGELOG.md) 中都有条目。发布版本在 GitHub 上公开。

**预编译软件包：** 每个发布版本都附带适用于 Windows（zip）、Linux（tar.gz）和 macOS（Apple 芯片与 Intel，tar.gz）的软件包，内含程序、许可证和本 README，旁边附有各自的 SHA-256。它们由本仓库的 `Release binaries` 工作流构建。请从 Releases 页面下载；在 Linux 上，窗口需要 X11 或 Wayland。

## 📂 仓库结构

<p align="center">
  <img src="images/repository-structure.svg" alt="EH3D-ROUTEPRO 的仓库结构" width="100%">
</p>

<details>
<summary>目录树的文本版</summary>

```text
EH3D-ROUTEPRO/
├── src/
│   ├── job.rs                                   把 HP-GL 路径转换为铣削作业
│   ├── app.rs texts.rs                          应用程序及其八种语言的文本
│   ├── eh3dfile.rs                              .eh3d 项目：读入作业，存入计划
│   ├── bin/                                     routepro、routepro-console 和 routepro-plan
│   ├── hpgl.rs                                  程序所切割的绘图文件，以及切割前对文件的检查
│   ├── offset.rs                                铣刀中心的路径：按铣刀半径偏移的闭合路径
│   └── lib.rs                                   库：用于 Bungard CCD 机器的 HP-GL 铣削前端
├── protocol/src/
│   ├── route.rs                                 每条路径的多次走刀、下刀、切削和抬刀
│   └── lib.rs                                   重新导出 EH3D-DRILLPRO 的协议
├── tests/                                       HP-GL 解析、路径规划、经典界面和所有语言的界面
├── docs/                                        协议说明、经典界面
├── testdata/                                    为测试编写的小型示例文件
├── config/                                      逐行解释的基本配置
├── examples/                                    示例：从方形到10万个点
├── tools/                                       CI 检查、README 检查和图片工具
├── images/                                      横幅图、两张图片和屏幕截图
├── .github/                                     CI 与发布工作流、Issue 和 PR 模板
├── build.sh build.bat                           构建和测试脚本
├── run.sh run.bat                               启动程序
├── eh3d.project.json                            清单：版本、角色、成熟度和构建命令
├── Cargo.toml Cargo.lock                        Rust 包及其锁定的依赖
├── rust-toolchain.toml                          固定的 Rust 工具链
├── CHANGELOG.md                                 每个版本的变更
├── AGENTS.md                                    修改本仓库的人需要遵守的规则
├── SECURITY.md SUPPORT.md                       如何报告漏洞及在哪里提问
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   参与贡献、行为准则和许可证
```

</details>

## 🗺️ 路线图与已知限制

**目前已知的限制**

* 在一台 Bungard CCD 机器上运行过一个完整的铣削作业，与 EH3D-DRILLPRO 共用的串行协议在一台 Bungard CCD MTC 上试过（三个轴的回参考点和每个轴的运动）。主轴、吸尘器、换刀、每毫米步数（只与原版配置核对过）以及其他任何内容都不宣称已测试。
* 只能识别 HP-GL 命令 `IN`、`SP`、`PU`、`PD`、`PA` 和 `PR`；其他命令只计数并忽略，绝不会导致失败。
* 读取器和规划器只用为测试编写的小型示例文件试过。
* 程序需要 EH3D-DRILLPRO 的文件夹放在它旁边，因为它按路径依赖该项目。
* ATC 型号的换刀器尚未在真实机器上运行；XL 型号不在范围内。中文和日文需要系统字体中有 CJK 字体。

**下一步**

* 在机器上确认每毫米步数、主轴、吸尘器输出和换刀。
* 用真实电路板的绘图文件试验 HP-GL 读取器。
* 改用计划中的 [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS) 共享读取器来读取 HP-GL。

## 🌍 语言

README 和文本提供英语、西班牙语、法语、意大利语、德语、汉语、日语和欧洲葡萄牙语版本。

## 🔗 相关项目

* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO): 钻孔姊妹项目；本项目使用它的协议、屏幕和语言
* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): 套件共享的 G-code 和 Excellon 读取器；HP-GL 计划放在那里
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON): 套件的项目容器和机器遥测类型
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD)：装在机器箱内的 ESP32-S3 节点（以太网或 Wi-Fi），通过自己的串口发出步进，时序是 USB 适配器保持不了的，并读取机器的指示灯、控制主轴驱动器；它有自己的网页面板
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER)： EH3D 家族的中心：接收本程序（`connection = server`）和其他客户端的作业，并通过节点在机器上执行

## 📚 文档

* [协议说明](docs/PROTOCOL.md): 已知的控制单元驱动方式（与 EH3D-DRILLPRO 共用），以及哪些仍是假设。
* [连接与调整](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/CONNECTION.md)：机器文件、三种连接方式和每个值
* [经典界面](docs/CLASSIC.md)：如何复现并核对 MS-DOS 程序的界面
* [更新日志](CHANGELOG.md)
* [范围](docs/SCOPE.md)： 程序的用途、不做什么，以及永远不由它决定的事。
* [需求](docs/REQUIREMENTS.md)： 功能登记表、每项的状态以及证明它的测试。
* [状态](docs/STATUS.md)： 已有的、缺少的和仍未决定的。
* [暂不包含](docs/NOT_YET.md)： 本版本暂不包含的好想法。
* [第三方声明](docs/THIRD_PARTY_NOTICES)： 构建程序所用的 crate、它们的许可证和版权声明。
* [修改仓库的规则](AGENTS.md)： 修改本仓库的人需要遵守的规则。

## 🤝 参与贡献与社区

* 提交 Pull Request 之前请运行 `cargo fmt --all --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace` 和 `python -I tools/ci_validate.py`：必须全部通过。参见 [CONTRIBUTING.md](CONTRIBUTING.md) 和[行为准则](CODE_OF_CONDUCT.md)。
* README 有八种语言：修改文字时要同步修改全部八个文件，两张图片由 `tools/make_architecture.py` 和 `tools/make_structure.py` 根据 `docs/architecture.json` 和 `docs/structure.json` 绘制。
* 不要把仅在模拟器上试过的东西描述为已在机器上运行。
* 请私下报告漏洞：[SECURITY.md](SECURITY.md)。问题、想法和报告：electrohobby3d@gmail.com（[SUPPORT.md](SUPPORT.md)）。

## 👤 作者

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 许可证

软件：GPL-3.0-or-later。见 [LICENSE](LICENSE)。套件的硬件设计使用 CERN OHL-S。
