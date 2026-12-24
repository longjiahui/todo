---
name: todo
description: 管理本地待办项目：一个项目是一个 .db 文件，仓库本地库固定在 <仓库根>/.todo/todo.db，全局项目登记在应用数据目录。通过全 JSON 的 Rust CLI 添加、完成、改期、编辑、删除、查询任务，并用 todo view 唤起 Tauri 桌面端（多窗口、托盘、看板与项目管理）。Use when 用户说「加个待办」「记一下要做…」「今天有什么待办」「今天要做什么」「完成了…」「把…挪到明天」「看看待办」「打开待办桌面端」「待办看板」，或提到 todo、待办、今日清单、任务看板。
---

# Todo（多项目待办）

桌面端与 CLI 共用 Rust 核心。每个项目是一个独立的 `.db` 文件：

- **仓库本地库**：固定放在仓库根目录的 `.todo/todo.db`，随仓库走，不需要也不自动登记。
- **已登记项目**：登记在应用数据目录的 `registry.json`（Windows 为 `%APPDATA%\TodoToday`），由桌面端或 `T view` 写入。

不要直接改 `registry.json` 或 SQLite 文件。

## 命令入口

下文 `T` 代表：

```bash
sh "<本技能目录>/scripts/todo.sh"
```

把 `<本技能目录>` 换成包含 `SKILL.md` 的绝对路径（目录名通常是 `todo`）。技能自带 CLI（`bin/todo(.exe)`）与桌面端（`bin/todo-desktop(.exe)`），launcher 不需要 Node，只使用 `TODO_BIN`（若设置）或技能目录内的 `bin/todo(.exe)`，不依赖 PATH 或上级目录。不要绕过它去猜 exe 路径。

## 项目选择（选择器放在子命令之前）

按以下优先级确定项目：

1. 用户给了 `.db` 路径 → `T --db <路径> <命令> [参数]`
2. 用户点名了已登记项目 → `T --project <名称或ID> <命令> [参数]`
3. 否则**不带选择器** → `T <命令> [参数]`：CLI 从当前目录向上查找最近的 `.todo/todo.db`（遇到 `.git` 边界即停止），找到就直接使用；普通命令不登记。

- `--project` 与 `--db` 只能给一个，且必须写在子命令之前；`projects` 与 `init` 不接受选择器。
- `--project` 接受 `T projects` 返回的 `name`（去首尾空格、忽略英文大小写）或完整 `id`；名称不能唯一时改用 `id`。
- `--db` 必须是已存在且校验通过的待办库；普通命令**不登记**，只有 `view` 会自动登记未登记的合法库（自动发现的本地库也一样）。
- 不带选择器报 `USAGE`：当前目录及上级没有本地库。先 `T projects` 看已登记项目；用户想在这个仓库建本地库时，**先征得同意**再 `T init [--name "<名称>"]` —— 在最近的 git 仓库根创建 `.todo/todo.db`（默认名称取目录名；不覆盖已有库；不登记、不改 `.gitignore`）；否则问用户用哪个项目。
- 用户没点名项目且没有本地库时，先 `T projects`；只有一个项目或上下文明显时直接用，否则问用户。不要猜任务 ID。

## 输出协议

- 成功：stdout 恰好一行 `{"ok":true,"data":...}`，退出码 `0`。
- 失败：stdout 为空，stderr 恰好一行 `{"ok":false,"error":{"code":"...","message":"...","details":{...}}}`。
- 退出码：`2` 用法/参数，`3` 目标不存在，`4` 状态冲突（如已完成任务改期）或数据库忙，`5` 文件/数据库/开窗/启动器失败，`1` 内部错误。
- `--help` 是给人看的纯文本，不是 JSON。
- 向用户汇报时解析 JSON，不要把整段信封原样倒给用户；保留标题、日期、ID 与错误里的中文 `message`。

## 命令速查

| 命令 | 作用 | 关键参数 / 返回 |
| --- | --- | --- |
| `init [--name <名称>]` | 在最近 git 仓库根创建 `<仓库根>/.todo/todo.db` | 不覆盖已有库（`PROJECT_PATH_EXISTS`）；不登记、不改 `.gitignore`；返回 `project/path/created`；无选择器 |
| `projects` | 列出登记项目 | 返回 `name/id/path/exists/isOpen/lastActive`；无选择器 |
| `today` | 今日板原始数据 | `project/date/stats/overdue/today/done` |
| `add <标题>` | 添加一条任务 | `--due <时间>` 默认 `today`；`--priority 1\|2\|3` 默认 `2`；`--tag <标签>` 可重复；`--note <文本>`；返回 `task` |
| `edit <id>` | 改字段，至少一项 | `--title`、`--due`、`--priority`、`--tag`（可重复，整体替换）、`--clear-tags`、`--note`、`--clear-note` |
| `done <id>` | 标记完成，幂等 | 返回 `task` |
| `undo <id>` | 撤销完成，幂等 | 返回 `task` |
| `reschedule <id> <时间>` | 只改到期日 | 已完成任务报 `TASK_DONE`，需先 `undo` |
| `delete <id>` | 永久删除单条任务 | 不可恢复；仅在用户明确要删时执行；返回 `deleted` |
| `list` | 查询未完成或历史 | `--state open\|done`（默认 `open`）；`--tag` 精确；`--query` 搜标题/备注/标签；`--done-from/--done-to YYYY-MM-DD`（仅 done）；`--limit 1..200` 默认 50；`--cursor` |
| `view` | 打开或聚焦项目窗口 | 返回 `outcome: opened\|focused`、`project`、`registered`；未登记的本地库或 `--db` 会先登记 |

`Task` 字段固定：`id, title, due, priority, tags, note, done, completedAt, createdAt, updatedAt`。`due` 是 `YYYY-MM-DD`；时间戳是带时区偏移的 ISO 8601；未完成时 `completedAt` 为 `null`。

## 日期、优先级、标签

- **时间**：`today` / `tomorrow` / `yesterday` / `+N` / `-N` / `YYYY-MM-DD`；也接受 `今天/明天/昨天`。“周五”“下周一”由调用方先换算成具体日期；相对值由后端在落库那一刻按本地日期解析。
- **优先级**：`1` 高（P1）、`2` 中（P2）、`3` 低（P3）。
- **标签**：单个标签不含逗号或分号，最多 24 字、每任务最多 8 个；存储时去掉 `#` 并去重。`edit --tag` 传多个会把标签集整体替换成这些标签；清空用 `--clear-tags`。
- **备注**：`--note ""` 或 `--clear-note` 清空。`--tag` 与 `--clear-tags` 不能同时给，备注同理。

## 常用示例

```bash
# 仓库本地库：首次在仓库任意目录执行（会落在仓库根的 .todo/todo.db）
T init --name "我的项目"
T add "写周报" --due tomorrow --priority 1 --tag 工作 --tag 周报 --note "周五前同步团队"
T today
T list --state open --query 周报
T done 1
T view

# 已登记项目
T projects
T --project "我的待办" add "预约复诊" --due +3 --priority 2
T --project "我的待办" today
T --project "我的待办" list --state open --query 复诊
T --project "我的待办" undo 12
T --project "我的待办" reschedule 12 +3
T --project "我的待办" edit 12 --title "预约复诊（改约）" --clear-tags --note "改到周六上午"
T --project "我的待办" list --state done --done-from 2026-12-01 --done-to 2026-12-31 --limit 20
T --project "我的待办" view

# 任意外部数据库（view 会登记）
T --db "D:/待办/学习 2026.db" view
```

## 规则

- **先拿 ID 再操作**：先 `today` / `list` 找到 ID；`delete` 只在用户明确要求时执行。任务删除不可恢复，没有撤销令牌或回收站。
- **批量**：CLI 一次只改一条任务；多条操作逐条执行并在汇报里列明结果，不要用脚本直接写库。
- **`init`**：只在用户要求或同意后执行；它只建库，不改 `.gitignore`。本地库是否提交进 git 由仓库决定：团队共享就提交（SQLite 是二进制，合并冲突需人工保留一份），个人本地就忽略并加入 `.gitignore`（由用户或仓库自己改）。
- **`view`**：应用未运行则冷启动；项目窗口已存在（含最小化/其他虚拟桌面）则还原聚焦；零窗口先复用空状态窗，否则新开窗。绝不要用浏览器打开生成的 HTML，也没有 `board.html` 或 `--no-open`。
- **桌面端写操作**：桌面端可完成任务的增删改查、项目新建/打开/重命名/移出登记/重新定位/移入回收站。CLI 不提供项目登记管理；需要管理项目时让用户在桌面端“管理项目”里操作，或 `view` 唤起。
- **刷新**：CLI 修改的是磁盘上的项目库；已打开的桌面窗口由后端监视线程在约 1 秒内自动刷新，无需提醒用户重开。
- **完成状态**：逾期任务留在逾期区，不会自动顺延；完成后计入“今日已完成”，需要顺延就 `reschedule`。已完成任务不能直接改期，先 `undo`。
- **作用域**：无选择器只读写最近的 `.todo/todo.db`；`--project` 只查登记表；`--db` 只读写该文件；不跨项目搜索或合计。
- **错误**：按 `error.code` 分支；`PROJECT_NOT_FOUND` 需要重新 `projects`，`DB_BUSY` 可稍后重试，`TASK_DONE` 先 `undo`；`USAGE` 且无本地库时按“项目选择”处理；`BINARY_NOT_FOUND` / `LAUNCH_FAILED` 让用户重新安装完整技能目录（技能自带 `bin/todo.exe`）或设置 `TODO_BIN`；`VIEW_FAILED` 检查技能内 `bin/todo-desktop.exe` 是否与 `todo.exe` 同目录（或设置 `TODO_DESKTOP_EXE`）。不要展示原始堆栈。

完整参数、输出结构、数据库字段、托盘与多窗口规则、排障见 [REFERENCE.md](./REFERENCE.md)；发布包安装与环境变量见 [INSTALL.md](./INSTALL.md)。
