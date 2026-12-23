# 今日待办（TodoToday）

一个本地优先、一项目一 `.db` 的待办工具：Tauri 桌面端负责看板、多窗口、托盘与项目管理，Rust CLI 提供全 JSON 的终端接口。两者共用 `todo-core`，没有第二套数据规则。

项目仓库位于工作区的 `todo/` 子目录；OpenCode 技能入口在仓库内 `.opencode/skills/todo/SKILL.md`。

## 目录

```text
todo/                            # 本仓库根目录（工作区的 todo 子目录）
├── .opencode/skills/todo/      # OpenCode 技能（SKILL.md）
├── REFERENCE.md                # CLI 协议、数据模型与排障手册
├── Cargo.toml                  # Rust workspace
├── crates/todo-core/           # SQLite、校验、看板查询、项目登记
├── apps/cli/                   # todo.exe：全 JSON CLI
├── apps/desktop/
│   ├── src/                    # Vue 3 + TypeScript + Tailwind CSS v4 + shadcn-vue 界面
│   └── src-tauri/              # Tauri 多窗口、托盘、命令
├── scripts/                    # build.mjs / verify.mjs
├── assets/icon.svg             # 品牌图标源
└── bin/                        # 构建产物：todo.exe、todo-desktop.exe（不提交）
```

## 环境

- Rust 1.94+（Tauri 2.13 与 dialog 插件要求；开发机使用 stable 1.100）
- Node.js 20+、pnpm 10
- Windows 10/11 自带 WebView2；当前只构建并验证 Windows 便携版
- 所有系统相关能力经 Tauri、`trash`、`dirs` 等跨平台接口实现，不写 Windows 专属业务分支，为后续 macOS/Linux 留接缝

## 开发与构建

```bash
cd todo
pnpm install
pnpm dev                 # 启动 Vite + Tauri 开发窗口
pnpm verify              # 格式、Clippy、Rust 测试、前端测试、类型检查与前端构建
pnpm build               # 产出 bin/todo.exe 与 bin/todo-desktop.exe（Windows 便携版）
pnpm build:web           # 只构建前端
```

首次使用 Tauri 依赖时无需全局安装 `cargo tauri`，仓库内 `@tauri-apps/cli` 已处理。

## 运行

以下命令默认在工作区根目录（`C:\Users\longj\Desktop\opencode-default-workspace`）执行；项目仓库在 `todo/`。

- 桌面端：直接运行 `todo/bin/todo-desktop.exe`。没有项目时进入空状态，新建或打开 `.db`；已有登记项目时恢复上次活动项目窗口。
- 终端：`todo/bin/todo.exe --help`，或 `todo/bin/todo.exe projects`；进入 `todo/` 后也可写 `bin/todo.exe`。
- 从终端唤起桌面端：`todo/bin/todo.exe --project "我的待办" view`，或 `todo/bin/todo.exe --db "D:/待办/学习.db" view`。`view` 会在项目窗口已存在时聚焦它，否则复用空状态窗或新开窗；未登记的合法 `--db` 会自动登记。

## 数据位置

- 应用数据根目录：`dirs::data_dir()/TodoToday`（Windows 为 `%APPDATA%\TodoToday`）。
- 默认项目目录：`<数据根>/TodoProjects/`，新建项目时可在系统保存对话框中改为任意位置。
- 登记表：`<数据根>/registry.json`。
- 界面主题（跟随系统 / 浅色 / 深色，默认跟随系统）只存在 WebView 的 `localStorage["todotoday.theme"]`，不写入数据目录；同源窗口通过 `storage` 事件与 Tauri 前端事件 `theme-changed` 保持同步。
- 一个项目就是一个 `.db` 文件，库内保存任务、项目 ID、显示名与 `revision`；重命名只改显示名，不碰文件名。
- `TODO_HOME` 环境变量可覆盖数据根目录（测试隔离用），`TODO_DESKTOP_EXE` 可覆盖 `view` 查找桌面端的位置。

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
- `apps/cli/tests/cli.rs`：全 JSON 协议、选择器、退出码、`--db` 不登记、`projects` 例外、`view` 失败路径。
- `apps/desktop/src/**/*.test.ts`：前端错误映射与交互单元测试；多窗口/托盘依赖真实 Tauri 窗口，通过 `pnpm dev` 或 `todo/bin/todo-desktop.exe` 人工冒烟。

## 边界

不做账号、云同步、协作、AI、自动更新、自启动、全局热键、系统通知提醒、任务多选、拖拽排序、子任务、重复任务、提醒、附件、跨项目搜索或任务删除回收站。项目文件删除走系统回收站；回收站失败只报错，不降级为永久删除。
