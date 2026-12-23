# 梦幻成长账本

一个本地运行的《梦幻西游》电脑版角色成长小工具：用 Rust + Tauri 2 写成，读取三张游戏窗口截图，管理多个角色，并根据目标等级算清还需要多少经验与储备金。

![梦幻成长账本界面](docs/screenshot.png)

## 能做什么

- **三张截图，三类字段**
  - 人物状态：角色名称、门派、当前等级、升级经验、获得经验。
  - 师门技能：主技能面板里的 7 项技能等级。
  - 道具行囊：当前储备金与存银。
- **目标等级规划**：输入目标等级后实时计算人物升级经验、7 项师门技能经验、合计所需经验、所需储备金，以及分别还差多少。
- **多角色管理**：角色各自保存姓名、门派、等级、经验、储备金与 7 项技能；可以随时新增、切换、编辑和删除，互不覆盖。
- **识别结果可校正**：OCR 填进去的数字仍可直接改；也可以完全手动新建角色并填写资料。
- **本地优先**：截图只在本机交给 Windows 自带的简体中文 OCR，不上传；角色数据存在本机 JSON 文件里。
- **已预留菜单**：侧边栏的“物品管理”和“今日收益”都能点开，展示下一阶段规划；数据模型中的 `items` 与 `earnings` 字段也已留好。

## 快速开始

### 环境

- Windows 10 / 11 x64，已安装 WebView2 Runtime。
- Node.js 20.19+（本项目用 Node 22 验证）及 npm。
- Rust stable（`rustc` / `cargo`）。
- Windows 的“简体中文”OCR 语言能力（系统设置 → 时间和语言 → 语言和区域 → 中文(简体) → 语言选项 → 可选功能中启用“Windows 中文 OCR”/光学字符识别）。
- 一个可用的 C/C++ 链接环境。推荐按 [Tauri 的 Windows 前置要求](https://v2.tauri.app/start/prerequisites/) 安装 Visual Studio C++ Build Tools；本机则使用已有的 MinGW-w64 GNU 工具链完成构建与验证。

> 截图识别只支持 Windows，因为实现使用系统自带的 `Windows.Media.Ocr`。计算、存储等 Rust 逻辑不依赖 OCR 语言包。

### 开发与运行

```powershell
npm install
npm run tauri dev
```

如果当前终端还没有配置 Rust / MinGW 的 PATH，可以直接运行本仓库的辅助脚本（只调整当前进程的环境变量，不会安装软件或修改系统设置）：

```powershell
.\scripts\dev.ps1       # 开发运行
.\scripts\build.ps1     # npm run tauri build；加 -NoBundle 只构建 release exe
.\scripts\test.ps1      # 前端构建 + Rust 测试 + clippy
```

前端单独检查与构建：

```powershell
npm run check
npm run build
```

Rust 测试：

```powershell
cargo test --manifest-path src-tauri/Cargo.toml
```

首次直接执行 Rust 测试前，先跑一次 `npm run build`，让 Tauri 的编译期配置能找到并嵌入前端产物。辅助脚本 `scripts/test.ps1` 会自动按顺序完成前端构建、Rust 测试与 clippy。

测试里包含真实环境 OCR 用例：若系统缺少简体中文 OCR 语言包，该用例会打印提示并跳过；其余计算和存储测试照常执行。

### 打包安装程序

```powershell
npm run tauri build
```

默认配置生成 NSIS 安装包（简体中文，按当前用户安装），输出在 `src-tauri/target/release/bundle/nsis/`。

### 便携 ZIP 与 GitHub Release

先完成安装包构建（或 `scripts\build.ps1 -NoBundle` 只构建 release exe），再运行：

```powershell
.\scripts\package_portable.ps1
```

它会生成 `release-artifacts/mhxy-growth-ledger_0.1.1_windows-x64-portable.zip`：解压后即可运行 exe，里面带有中文 `README.txt`；如果构建产物需要 `WebView2Loader.dll`（例如本机 GNU 工具链），也会一并打包。同时生成 `.sha256` 校验文件。`release-artifacts/` 不提交到 Git，是一次性的发布产物。

仓库带有 [`.github/workflows/release.yml`](.github/workflows/release.yml)：只要仓库已有 GitHub 远程仓库，推送一个与 `package.json` 版本一致的版本标签，就会在 GitHub 的 Windows runner 上重新构建安装程序、便携 ZIP 和校验文件，并发布到 GitHub Release。发布资产统一使用 ASCII 文件名：`mhxy-growth-ledger_<版本>_windows-x64-portable.zip`、同名 `.sha256` 和 `mhxy-growth-ledger_<版本>_windows-x64-setup.exe`。

```powershell
git tag v0.1.1
git push origin v0.1.1
```

也可以在该仓库的 **Actions → Release Windows build → Run workflow** 里手动输入 `v0.1.1` 触发。工作流只使用 GitHub 自动提供的 `GITHUB_TOKEN`（需要 `contents: write`，文件里已声明），不需要把个人令牌存进仓库。发布新版本前，请同时修改 `package.json`、`src-tauri/tauri.conf.json` 和 `src-tauri/Cargo.toml` 的版本号，否则工作流会因为标签与程序版本不一致而停止。

如果使用 GNU 版 Rust 工具链，需要让 Cargo 找到 `gcc`、`dlltool`、`as`、`windres`。可把 MinGW 的 `bin` 放到 `PATH` 最前面，并设置：

```powershell
$mingw = 'C:\path\to\mingw64\bin'
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "$mingw\gcc.exe"
$env:CC = "$mingw\gcc.exe"
$env:AR = "$mingw\ar.exe"
$env:WINDRES = "$mingw\windres.exe"
```

## 使用方式

1. 首次打开，点击 **“选择人物状态截图”**，选中一张完整的游戏“人物状态”窗口截图。工具会识别并自动创建第一位角色。
2. 在上方“截图识别”区域继续选择“师门技能”和“道具行囊”截图，结果会填入当前选中的角色。三张图对应的按钮在截图识别卡片中。
3. 在“目标等级”处输入、加减或点常用等级。下方立即更新：
   - **经验还差** = 人物升级所需经验 + 7 项技能所需经验 − 现有可用经验；
   - **储备金还差** = 7 项技能所需储备金 − 现有储备金。
4. 侧边栏“＋”可以继续添加角色；点角色行切换。每位角色的数据独立保存、自动落盘。
5. 需要修正识别结果时，点“编辑资料”改角色字段；技能卡里的数字、目标技能等级也可直接改。

### 图中读序与示例

- 7 项技能按截图 **从上到下、从左到右** 编号：
  - 第一行：技能 1（20）、技能 2（30）、技能 3（40）；
  - 第二行：技能 4（65）、技能 5（65）、技能 6（40）；
  - 第三行：技能 7（59）。
- 初始界面提供“先载入截图里的示例角色看看”，其数字完全来自任务附带的三张截图，方便不选文件也能查看完整账单。示例角色是可编辑、可删除的普通角色，不会自动联网或写入其他位置。

用三张示例截图、目标等级 **69** 的结果：

| 项目 | 精确值 |
| --- | ---: |
| 人物升级经验（55 → 69） | 16,642,494 |
| 7 项技能经验（目标 79 级） | 29,194,825 |
| **所需经验合计** | **45,837,319** |
| 现有可用经验 | 9,794,377 |
| **经验还差** | **36,042,942** |
| 技能所需储备金 | 10,968,931 |
| 现有储备金 | 65,999 |
| **储备金还差** | **10,902,932** |

## 计算口径

所有数据表都在 Rust 中离线计算，不依赖运行时网络。

### 人物升级经验

`从 L 级升到 T 级所需经验 = LEVEL_EXP[L] + … + LEVEL_EXP[T-1]`。

`LEVEL_EXP[i]` 是官方“等级换算经验”里 `i → i+1` 的所需经验（0–174 级对应到 175 级）。人物等级范围 1–175。

### 师门技能目标

- **跟随等级（默认）**：`min(目标等级 + 10, 150)`。这是按飞升前“技能最多高于人物等级 10 级、单项 150 级封顶”做的保守规划。
- **自定义**：可设 0–180 级，适合要考虑飞升 / 渡劫后上限的规划。已有技能等级高于目标时不回退，也不产生多余费用。

每项技能从当前等级升到 `max(当前等级, 技能目标)`，逐级累加官方的技能经验与游戏币成本。游戏里点技能时储备金优先抵扣所需游戏币，因此这里的“所需储备金”就是这 7 项技能在目标等级下的游戏币成本之和。

### 差额与存银

- **所需经验** = 人物升级经验 + 7 项技能经验。
- **经验还差** = `max(所需经验 − 获得经验, 0)`。
- **储备金还差** = `max(技能所需储备金 − 储备金, 0)`。
- 只使用第三张截图里的 **储备金**（示例为 65,999 两）参与抵扣；**存银**（示例为 1,185,607 两）只读展示，不参与储备金缺口计算。
- 第一张截图的“获得经验”被当作当前可用经验；“升级经验”只用于展示、核对（识别时会与当前等级对应的官方单级经验比较，不一致会提示）。这两个字段都可以在“编辑资料”里手动修正。

### 数据来源

数据查询自网易《梦幻西游》电脑版官方综合工具箱 `https://xyq.163.com/tools/` 使用的接口，快照时间为 **2026-12-23**：

- `/api/get_role_need_exp_to_grade`
- `/api/get_school_skill_upgrade_need`

快照在 [`scripts/official-snapshot.json`](scripts/official-snapshot.json)，由 [`scripts/fetch_official_data.py`](scripts/fetch_official_data.py) 生成 [`src-tauri/src/game_data.rs`](src-tauri/src/game_data.rs)。游戏版本更新后若官方数值变化，可执行：

```powershell
python scripts/fetch_official_data.py --refresh
```

再重新运行 Rust 测试并提交新的数据快照。计算为离线规划参考，最终以游戏内实际显示为准。

## 截图 OCR 说明

实现位于 [`src-tauri/src/ocr.rs`](src-tauri/src/ocr.rs)，做法是：

1. 校验截图与对应游戏窗口的宽高比，并等比归一化到参考窗口尺寸：
   - 人物状态 254×446；
   - 主技能 444×459；
   - 道具行囊 311×451。
2. 对固定字段区域裁剪、放大和调整对比度，再逐字段交给 Windows OCR。比整图识别更抗游戏背景的细横纹。
3. 人物截图的姓名区域会先清理示例里遮住前两个字的高亮鼠标指针；技能等级逐个裁剪自 7 个等级胶囊。数值只保留 OCR 行中的 ASCII 数字。
4. 名字末尾的小假名“く”容易被 OCR 读成相似括号，命中常见误识别时纠正为“く”并给出警告，让用户核对。

注意事项：

- 需要完整窗口截图；只要比例一致，截图按原窗口等比放大也支持。高度裁剪过、带入桌面其他区域、强遮挡或改成不同 UI 布局的截图可能识别失败。
- 字体/遮挡仍可能造成误读，所有识别出的字段都能手动改；没有识别到的技能会显示 0 并带提醒，需要手动填。
- 截图只在本地处理，解码和 OCR 临时图放系统临时目录并在用完后删除。工具不截图、不读取游戏进程内存、不模拟游戏操作。
- 截图字段坐标按任务附带的三张原图（及其等比缩放）校准，不保证适配未来游戏 UI 改版或第三方界面整合。

## 本地数据

Windows 上数据保存在：

```text
%APPDATA%\com.mhxy.growthledger\data.json
```

文件是带 `version` 的 UTF-8 JSON；每次改动先在内存副本上计算，再写入本机文件，成功后才替换内存状态。若启动时读到损坏的 JSON，会先把原文件复制为 `data.corrupt-<时间戳>.json` 再以空数据启动，避免静默丢失原内容。

`AppData` 当前结构：

```json
{
  "version": 1,
  "selectedId": "…",
  "characters": [],
  "items": [],
  "earnings": []
}
```

`items` 与 `earnings` 是给“物品管理”“今日收益”预留的字段；目前菜单展示的是规划页，不会伪造数据或假装功能已经实现。

## 项目结构

```text
.
├─ src/                         React + TypeScript 前端
│  ├─ App.tsx                   页面状态、多角色、OCR 导入与自动保存
│  ├─ api.ts                    Tauri command 封装
│  ├─ components/               侧边栏、成长页、弹窗、占位页
│  ├─ lib/format.ts             数字与目标辅助
│  └─ styles.css                完整界面样式
├─ src-tauri/
│  ├─ src/game_data.rs          官方升级 / 技能成本快照（生成）
│  ├─ src/calculator.rs         成长规划计算与测试
│  ├─ src/ocr.rs                Windows OCR、字段裁剪与示例测试
│  ├─ src/storage.rs            JSON 本地存储、多角色操作与测试
│  ├─ src/models.rs             数据模型与序列化
│  ├─ src/lib.rs                Tauri commands 与应用装配
│  └─ tauri.conf.json           窗口 / 打包 / 权限配置
├─ fixtures/screenshots/        用户提供的三张原始截图
├─ scripts/                     官方数据抓取、快照与生成脚本
├─ docs/screenshot.png          应用实机截图
├─ docs/portable-readme.txt    便携 ZIP 内的中文使用说明
├─ .github/workflows/release.yml 标签触发的 GitHub Release 发布
└─ README.md
```

## Tauri commands

| command | 作用 |
| --- | --- |
| `get_app_data` | 读取全部本地账本数据 |
| `add_character` / `add_demo_character` | 新建空白角色 / 加入截图示例角色 |
| `select_character` / `delete_character` | 切换或删除角色 |
| `save_character` | 校验、规范化并保存单个角色 |
| `calculate_plan` | 按当前角色计算经验与储备金账单 |
| `recognize_screenshot` | 在阻塞线程池执行指定类型的截图 OCR |

## 验证

- `npm run build`：TypeScript 严格检查、Vite 生产构建通过。
- `cargo test --manifest-path src-tauri/Cargo.toml`：11 项 Rust 测试通过，包含：
  - 三张真实示例截图的 OCR 字段全部命中；
  - 示例升到 69 级的经验、储备金与精确缺口；
  - 高目标自动技能上限 150、手动 180、资源已备足不为负、存银不抵扣；
  - 多角色新增、切换、编辑、删除与 JSON 重载。
- 本机桌面冒烟：用实际构建的 Tauri 窗口创建两个角色、通过原生文件选择框导入三张截图、切换角色分开核算、切自定义技能目标 180、编辑资料、删除确认，并在关闭重开后确认数据仍在。

## 已知边界

- 只处理人物状态、主技能、道具行囊这三种固定窗口；没有接游戏账号、CBG 或任何在线服务。
- 默认自动技能目标是飞升前上限 150；如目标等级很高，需要自己切“自定义”设到 180，并确认角色确实已满足飞升 / 渡劫条件。
- 默认把截图“获得经验”看作可直接用于升级的经验；如果游戏版本或角色状态使该字段含义不同，可在编辑资料里改成你实际的可用经验值。
- 物品管理、今日收益目前只有已预留的菜单入口、占位页和数据结构；物品入库/收益录入将在后续阶段实现。
- 没有云同步、跨机迁移或自动备份（损坏 JSON 仅做本机旁路副本）。
