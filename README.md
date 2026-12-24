# 今日待办（TodoToday）

一个本地优先、一项目一 `.db` 的待办工具：Tauri 桌面端负责看板、多窗口、托盘与项目管理，Rust CLI 提供全 JSON 的终端接口。两者共用 `todo-core`，没有第二套数据规则。

技能在 `skill/`，构建后自带 CLI 与桌面端（`skill/bin/`），并随 GitHub Release 技能包分发（不在本仓库内作为 OpenCode 技能被发现）。桌面端另有 NSIS 安装包。完整 CLI 协议、数据模型与排障见 [skill/REFERENCE.md](skill/REFERENCE.md)。

## 目录

```text
todo/                            # 本仓库根目录
├── skill/                      # 自包含技能：SKILL.md / REFERENCE.md / INSTALL.md / scripts/todo.sh / bin/（构建产物）
├── Cargo.toml                  # Rust workspace
├── crates/todo-core/           # SQLite、校验、看板查询、项目登记
├── apps/cli/                   # todo.exe：全 JSON CLI
├── apps/desktop/
│   ├── src/                    # Vue 3 + TypeScript + Tailwind CSS v4 + shadcn-vue 界面
│   └── src-tauri/              # Tauri 多窗口、托盘、命令
├── scripts/                    # build.mjs / release.mjs / verify.mjs / skill-check.mjs / skill.test.mjs
├── assets/icon.svg             # 品牌图标源
├── skill/bin/                  # 构建产物：技能自带的 todo.exe、todo-desktop.exe（不提交）
└── dist-release/               # pnpm build / release 产物：安装包、技能 zip 与 SHA256SUMS.txt（不提交）
```

## 环境

- Rust 1.94+（Tauri 2.13 与 dialog 插件要求；开发机使用 stable 1.100）
- Node.js 20+、pnpm 10
- Windows 10/11 自带 WebView2；当前只构建并验证 Windows x64（技能包 + NSIS 安装包）
- 所有系统相关能力经 Tauri、`trash`、`dirs` 等跨平台接口实现，不写 Windows 专属业务分支，为后续 macOS/Linux 留接缝

## 开发与构建

```bash
cd todo
pnpm install
pnpm dev                 # 启动 Vite + Tauri 开发窗口
pnpm verify              # 格式、Clippy、Rust 测试、技能检查、launcher 测试、前端测试、类型检查与前端构建
pnpm build               # 产出 skill/bin/ 下的 CLI 与桌面端，以及 dist-release/TodoToday_<版本>_x64-setup.exe
pnpm release             # 校验版本、构建并产出 dist-release/ 下的技能 zip、安装包与 SHA256SUMS.txt
pnpm build:web           # 只构建前端
```

`pnpm release` 先运行 `scripts/build.mjs`；复用已有 `skill/bin/` 与安装包可用 `node scripts/release.mjs --skip-build`。版本基准是根 `package.json` 的 `version`，脚本会校验 `Cargo.toml`、`apps/desktop/package.json`、`apps/desktop/src-tauri/tauri.conf.json` 与之一致；不一致直接失败。

首次使用 Tauri 依赖时无需全局安装 `cargo tauri`，仓库内 `@tauri-apps/cli` 已处理。

## 运行

以下命令在仓库根目录执行：

- 桌面端：运行安装包安装后从开始菜单启动，或直接运行 `skill/bin/todo-desktop.exe`；不显示控制台窗口。没有项目时进入空状态，新建或打开 `.db`；已有登记项目时恢复上次活动项目窗口。
- 终端：`skill/bin/todo.exe --help`，或 `skill/bin/todo.exe projects`。
- 仓库本地库：`skill/bin/todo.exe init [--name "<名称>"]` 在最近的 git 仓库根创建 `.todo/todo.db`（找不到 `.git` 用当前目录；已存在报 `PROJECT_PATH_EXISTS` 不覆盖；不登记、不改 `.gitignore`；是否提交进 git 由仓库自己决定）。之后不带选择器执行命令时，CLI 从当前目录向上查找最近的 `.todo/todo.db`，遇到 `.git` 边界停止；显式 `--project` / `--db` 仍可覆盖。
- 经技能 launcher：`sh skill/scripts/todo.sh <命令>`（发布包内为 `sh todo/scripts/todo.sh <命令>`）。技能自带 CLI，不需要 Node；launcher 只用 `TODO_BIN`（若设置）或技能目录内的 `bin/todo.exe`，不依赖 PATH 或上级目录，并透传 stdio 与退出码。
- 从终端唤起桌面端：`skill/bin/todo.exe view`（仓库本地库）、`skill/bin/todo.exe --project "我的待办" view` 或 `skill/bin/todo.exe --db "D:/待办/学习.db" view`。`view` 会在项目窗口已存在时聚焦它，否则复用空状态窗或新开窗；未登记的合法本地库或 `--db` 会先自动登记，普通命令不登记。

## 发布

- `pnpm build` 产出 `dist-release/TodoToday_<版本>_x64-setup.exe`（NSIS 桌面端安装包，当前用户安装）。
- `pnpm release` 产出 `dist-release/todo-v<版本>-windows-x64.zip`、桌面端安装包与 `dist-release/SHA256SUMS.txt`。
- zip 顶层目录必须是 `todo/`（技能 ID 取目录名），内含 `SKILL.md`、`REFERENCE.md`、`INSTALL.md`、`scripts/todo.sh`、`bin/todo.exe`、`bin/todo-desktop.exe`；技能自带 CLI 与桌面端，解压到技能目录即可使用，另有 [skill/INSTALL.md](skill/INSTALL.md) 说明。
- 把技能 zip、安装包与 `SHA256SUMS.txt` 作为 GitHub Release 资产上传；仓库暂不含 GitHub Actions 自动发布。

## 数据位置

- 应用数据根目录：`dirs::data_dir()/TodoToday`（Windows 为 `%APPDATA%\TodoToday`）。
- 默认项目目录：`<数据根>/TodoProjects/`，新建项目时可在系统保存对话框中改为任意位置。
- 登记表：`<数据根>/registry.json`，由桌面端与 CLI `view` 写入。
- 仓库本地库：`<仓库根>/.todo/todo.db`，与普通项目库格式相同（schema v2）；`init` 创建，不自动登记。
- 界面主题（跟随系统 / 浅色 / 深色，默认跟随系统）只存在 WebView 的 `localStorage["todotoday.theme"]`，不写入数据目录；同源窗口通过 `storage` 事件与 Tauri 前端事件 `theme-changed` 保持同步。
- 一个项目就是一个 `.db` 文件，库内保存任务、项目 ID、显示名与 `revision`；重命名只改显示名，不碰文件名。
- `TODO_HOME` 环境变量可覆盖数据根目录（测试隔离用），`TODO_DESKTOP_EXE` 可覆盖 `view` 查找桌面端的位置，`TODO_BIN` 可覆盖技能 launcher 使用的 CLI 路径。

## 多窗口规则

- 一个窗口同一时刻只绑定一个项目；一个项目至多一个窗口。
- 在当前窗口切换未打开的项目 = 改绑当前窗；切到另一窗口已打开的项目 = 只聚焦那扇窗，当前窗不变。
- 新建、打开 `.db`、`view`、托盘最近项目 = 打开或聚焦项目自己的窗口；零窗口时优先复用唯一的空状态窗。
- 关闭窗口即销毁；关掉最后一扇窗口后应用留在托盘，不再询问或提示；退出只在托盘菜单（“退出今日待办”）。
- 冷启动只恢复上次活动项目窗口，不恢复多窗口会话。

## 托盘

一个托盘图标跟随“活动项目”：当前聚焦窗口的项目；应用不在前台时为最后聚焦过的项目窗口；零窗口时无活动项目。

- 菜单头显示活动项目今日数量：`今天：未完成 N（今日到期 X · 逾期 Y）· 已完成 Z`。
- 快速添加唤起活动项目窗口并聚焦添加栏；最近项目最多 5 个，区分当前/已打开/文件丢失。
- 不做数字角标、独立快速添加小窗、跨项目合计或系统通知。

## 测试

- `crates/todo-core/tests/core.rs`：建库、CRUD、幂等、校验、列表与日期筛选、游标绑定、历史分页、项目登记与身份校验。
- `apps/cli/tests/cli.rs`：全 JSON 协议、选择器、退出码、`--db` 不登记、`projects` 例外、`init`、`.todo/todo.db` 自动发现与 `.git` 边界、`view` 登记与失败路径。
- `scripts/skill-check.mjs` / `scripts/skill.test.mjs`：技能 frontmatter、相对链接、launcher 语法与查找优先级、CLI 子命令与技能文档双向一致、仓库路径残留检查。
- `apps/desktop/src/**/*.test.ts`：前端错误映射与交互单元测试；多窗口/托盘依赖真实 Tauri 窗口，通过 `pnpm dev` 或 `skill/bin/todo-desktop.exe` / 安装包人工冒烟。

## 边界

不做账号、云同步、协作、AI、自动更新、自启动、全局热键、系统通知提醒、任务多选、拖拽排序、子任务、重复任务、提醒、附件、跨项目搜索或任务删除回收站。项目文件删除走系统回收站；回收站失败只报错，不降级为永久删除。
