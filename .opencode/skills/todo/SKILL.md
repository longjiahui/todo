---
name: todo
description: 管理本地待办项目：一个项目是一个 .db 文件，数据由应用数据目录登记。通过全 JSON 的 Rust CLI 添加、完成、改期、编辑、删除、查询任务，并用 todo view 唤起 Tauri 桌面端（多窗口、托盘、看板与项目管理）。Use when 用户说「加个待办」「记一下要做…」「今天有什么待办」「今天要做什么」「完成了…」「把…挪到明天」「看看待办」「打开待办桌面端」「待办看板」，或提到 todo、待办、今日清单、任务看板。
---

# Todo（多项目待办）

数据不在当前目录，也不在仓库里。桌面端与 CLI 共用 Rust 核心，所有项目登记在应用数据目录的 `registry.json`；每个项目的任务存在各自的 `.db` 文件中。

项目仓库位于工作区的 `todo/` 子目录。下文 `T` 是命令前缀，**在仓库根目录（`todo/`）执行**：

```bash
bin/todo.exe
```

Windows 用 `bin\todo.exe`；其他平台由构建产物生成 `bin/todo`。若没有可执行文件，先在仓库根目录执行 `pnpm build`。在工作区根目录执行时写 `todo/bin/todo.exe`。不要直接改 `registry.json` 或 SQLite。

## 必须先选项目

每条命令都必须且只能带一个选择器，**放在子命令之前**：

```bash
T --project <项目名称或项目ID> <命令> [参数]
T --db <已有 .db 路径> <命令> [参数]
T projects                         # 唯一不需要选择器的命令
```

- 没有默认项目、环境变量或当前目录回退。
- `--project` 接受 `T projects` 返回的 `name`（去首尾空格、忽略英文大小写）或完整 `id`；名称不能唯一时改用 `id`。
- `--db` 必须是已存在且校验通过的待办库；普通命令**不登记**，只有 `view` 会自动登记未登记的合法库。
- 用户没点名项目时，先 `T projects`；只有一个项目或上下文明显时直接用，否则问用户。不要猜任务 ID。

## 输出协议

- 成功：stdout 恰好一行 `{"ok":true,"data":...}`，退出码 `0`。
- 失败：stdout 为空，stderr 恰好一行 `{"ok":false,"error":{"code":"...","message":"...","details":{...}}}`。
- 退出码：`2` 用法/参数，`3` 目标不存在，`4` 状态冲突（如已完成任务改期）或数据库忙，`5` 文件/数据库/开窗失败，`1` 内部错误。
- `--help` 是给人看的纯文本，不是 JSON。
- 向用户汇报时解析 JSON，不要把整段信封原样倒给用户；保留标题、日期、ID 与错误里的中文 `message`。

## 命令速查

| 命令 | 作用 | 关键参数 / 返回 |
| --- | --- | --- |
| `projects` | 列出登记项目 | 返回 `name/id/path/exists/isOpen/lastActive`；无选择器 |
| `today` | 今日板原始数据 | `project/date/stats/overdue/today/done` |
| `add <标题>` | 添加一条任务 | `--due <时间>` 默认 `today`；`--priority 1\|2\|3` 默认 `2`；`--tag <标签>` 可重复；`--note <文本>`；返回 `task` |
| `edit <id>` | 改字段，至少一项 | `--title`、`--due`、`--priority`、`--tag`（可重复，整体替换）、`--clear-tags`、`--note`、`--clear-note` |
| `done <id>` | 标记完成，幂等 | 返回 `task` |
| `undo <id>` | 撤销完成，幂等 | 返回 `task` |
| `reschedule <id> <时间>` | 只改到期日 | 已完成任务报 `TASK_DONE`，需先 `undo` |
| `delete <id>` | 永久删除单条任务 | 不可恢复；仅在用户明确要删时执行；返回 `deleted` |
| `list` | 查询未完成或历史 | `--state open\|done`（默认 `open`）；`--tag` 精确；`--query` 搜标题/备注/标签；`--done-from/--done-to YYYY-MM-DD`（仅 done）；`--limit 1..200` 默认 50；`--cursor` |
| `view` | 打开或聚焦项目窗口 | 返回 `outcome: opened\|focused` 与 `project` |

`Task` 字段固定：`id, title, due, priority, tags, note, done, completedAt, createdAt, updatedAt`。`due` 是 `YYYY-MM-DD`；时间戳是带时区偏移的 ISO 8601；未完成时 `completedAt` 为 `null`。

## 日期、优先级、标签

- **时间**：`today` / `tomorrow` / `yesterday` / `+N` / `-N` / `YYYY-MM-DD`；也接受 `今天/明天/昨天`。“周五”“下周一”由调用方先换算成具体日期；相对值由后端在落库那一刻按本地日期解析。
- **优先级**：`1` 高（P1）、`2` 中（P2）、`3` 低（P3）。
- **标签**：单个标签不含逗号或分号，最多 24 字、每任务最多 8 个；存储时去掉 `#` 并去重。`edit --tag` 传多个会把标签集整体替换成这些标签；清空用 `--clear-tags`。
- **备注**：`--note ""` 或 `--clear-note` 清空。`--tag` 与 `--clear-tags` 不能同时给，备注同理。

## 常用示例

```bash
# 先看有哪些项目
T projects

# 添加：明天到期、P1、两个标签
T --project "我的待办" add "写周报" --due tomorrow --priority 1 --tag 工作 --tag 周报 --note "周五前同步团队"

# 今日概览
T --project "我的待办" today

# 找 ID（未完成，按标题/备注搜索）
T --project "我的待办" list --state open --query 周报

# 完成 / 撤销 / 改期
T --project "我的待办" done 12
T --project "我的待办" undo 12
T --project "我的待办" reschedule 12 +3

# 编辑
T --project "我的待办" edit 12 --title "预约复诊（改约）" --clear-tags --note "改到周六上午"

# 历史查询与分页
T --project "我的待办" list --state done --done-from 2026-12-01 --done-to 2026-12-31 --query 周报 --limit 20

# 打开/唤起桌面端并聚焦该项目的窗口
T --project "我的待办" view

# 任意外部数据库（view 会登记）
T --db "D:/待办/学习 2026.db" view
```

## 规则

- **先拿 ID 再操作**：先 `today` / `list` 找到 ID；`delete` 只在用户明确要求时执行。任务删除不可恢复，没有撤销令牌或回收站。
- **批量**：CLI 一次只改一条任务；多条操作逐条执行并在汇报里列明结果，不要用脚本直接写库。
- **`view`**：应用未运行则冷启动；项目窗口已存在（含最小化/其他虚拟桌面）则还原聚焦；零窗口先复用空状态窗，否则新开窗。绝不要用浏览器打开生成的 HTML，也没有 `board.html` 或 `--no-open`。
- **桌面端写操作**：桌面端可完成任务的增删改查、项目新建/打开/重命名/移出登记/重新定位/移入回收站。CLI 不提供项目登记管理；需要管理项目时让用户在桌面端“管理项目”里操作，或 `view` 唤起。
- **刷新**：CLI 修改的是磁盘上的项目库；已打开的桌面窗口由后端监视线程在约 1 秒内自动刷新，无需提醒用户重开。
- **完成状态**：逾期任务留在逾期区，不会自动顺延；完成后计入“今日已完成”，需要顺延就 `reschedule`。已完成任务不能直接改期，先 `undo`。
- **作用域**：`--project` 只查登记表；`--db` 只读写该文件；不跨项目搜索或合计。
- **错误**：按 `error.code` 分支；`PROJECT_NOT_FOUND` 需要重新 `projects`，`DB_BUSY` 可稍后重试，`TASK_DONE` 先 `undo`。不要展示原始堆栈。

完整参数、输出结构、数据库字段、托盘与多窗口规则、排障见 [REFERENCE.md](../../../REFERENCE.md)。
