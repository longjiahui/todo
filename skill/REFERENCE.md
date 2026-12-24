# Todo 参考手册

## 1. 运行入口

发布包解压后的技能目录名为 `todo/`：

```text
todo/
├── SKILL.md
├── REFERENCE.md
├── INSTALL.md
├── scripts/todo.sh
└── bin/
    ├── todo.exe
    └── todo-desktop.exe
```

日常统一经 launcher 调用（不需要 Node，只要 POSIX sh；Windows 用 Git Bash）：

```bash
sh todo/scripts/todo.sh --help
sh todo/scripts/todo.sh projects
```

`scripts/todo.sh` 按以下顺序查找程序：

1. `TODO_BIN`：设置了就必须存在且可执行，失败直接报错，不静默降级。
2. `<技能目录>/bin/todo.exe`（发布包布局；非 Windows 为 `bin/todo`）。
3. `<技能目录>/../bin/todo.exe`（源码仓库布局：`skill/` 与 `bin/` 同级）。
4. PATH 上的 `todo` / `todo.exe`。

launcher 原样透传参数、stdout/stderr 与退出码。找不到程序或无法执行时，按输出协议向 stderr 写一行 JSON（`BINARY_NOT_FOUND` / `LAUNCH_FAILED`，退出码 5），stdout 为空。

也可以直接运行 `todo/bin/todo.exe`、`todo/bin/todo-desktop.exe`；此时 `view` 按 `todo.exe` 同目录查找桌面端。

环境变量：`TODO_HOME` 覆盖应用数据根目录（测试隔离），`TODO_DESKTOP_EXE` 覆盖 `view` 启动的桌面端路径，`TODO_BIN` 覆盖 launcher 使用的 CLI 路径。数据根目录默认是 `dirs::data_dir()/TodoToday`，Windows 为 `%APPDATA%\TodoToday`。

## 2. CLI 选择器

```text
todo --project <名称或ID> <命令> [参数]
todo --db <路径> <命令> [参数]
todo <命令> [参数]                 # 使用最近的 .todo/todo.db
todo init [--name <名称>]
todo projects
```

- 优先级：显式 `--project` 或 `--db` > 自动发现的本地库。`--project` 与 `--db` 互斥，同时给报 `USAGE`；选择器必须写在子命令之前。
- 不带选择器且不是 `projects` / `init` 时，从当前工作目录逐级向上查找 `.todo/todo.db`，取最近的一个。检查完某一层后，如果该层含 `.git`（目录或 worktree 文件）就停止，不向父仓库借库；没有 git 边界时一直到文件系统根。找不到报 `USAGE`（退出码 2），消息提示 `todo init`、`--project` 或 `--db`。
- `init` 与 `projects` 不接受选择器，带选择器报 `USAGE`。
- 自动发现与 `--db` 指向的库都必须是已存在且校验通过的 v2 待办库；相对 `--db` 路径按调用时工作目录解析。普通命令不写登记表；只有 `view` 会把未登记的合法库登记进 `registry.json`。
- `--project` 按登记表匹配：先精确匹配完整项目 ID，再匹配显示名（去首尾空格、拉丁字母忽略大小写）。重名在登记层被禁止，若仍不唯一会报 `PROJECT_NOT_FOUND` 并提示改用 ID。
- 项目名/路径含空格或中文时直接用 shell 原生引号，例如 `--project "工作台 2026"`、`--db "D:/待办/学习 2026.db"`。

## 3. 命令与返回

### projects

无选择器。只读登记表，不创建文件。

```json
{"ok":true,"data":{"projects":[{"id":"uuid","name":"我的待办","path":"C:\\...\\我的待办.db","lastOpenedAt":"2026-12-23T17:17:49+08:00","lastActive":true,"isOpen":false,"exists":true}]}}
```

`isOpen` 来自桌面端维护的打开窗口集合；`lastActive` 是登记表中的上次活动项目（冷启动恢复用），不代表当前前台窗口。未登记的 `.todo/todo.db` 不会出现在列表里，直到对它执行 `view`。

### init

```text
todo init [--name <名称>]
```

- 从当前工作目录向上找最近的含 `.git`（目录或 worktree 文件）的目录作为仓库根；找不到则用当前工作目录。
- 创建 `<仓库根>/.todo/todo.db`（以 `create_new` 创建，不覆盖已有文件）；已存在报 `PROJECT_PATH_EXISTS`（退出码 5），不修改原文件。
- 默认项目名 = 仓库根目录名（去首尾空格，超过 80 字截断，取不到名字时用 `我的待办`）；`--name` 去首尾空格后校验非空且不超过 80 字（`INVALID_TITLE`，退出码 2）。
- 不修改 `.gitignore`，不写登记表。是否把 `.todo/todo.db` 提交进 git 由仓库自己决定：团队共享就提交（SQLite 为二进制，合并冲突需人工保留一份库），个人本地就忽略。
- 返回：

```json
{"project":{"id":"uuid","name":"我的项目","path":"C:\\repo\\.todo\\todo.db","revision":0},"path":"C:\\repo\\.todo\\todo.db","created":true}
```

### today

`data` 包含：`project{id,name,path,revision}`、`date`、`stats`、`overdue[]`、`today[]`、`done[]`（仅今日完成）。`stats`：`dueToday`、`overdue`、`doneToday`、`total`、`remaining`、`percent`。`total = dueToday + overdue + doneToday`，`remaining = dueToday + overdue`，`percent = round(doneToday / total * 100)`，无任务时为 0。不带选择器时使用最近的 `.todo/todo.db`。

### add / edit / done / undo / reschedule / delete

- `add <标题> [--due 时间] [--priority 1|2|3] [--tag 标签]... [--note 文本]`：返回 `{"task":Task}`。默认今天、P2。
- `edit <id> [--title] [--due] [--priority] [--tag]... [--clear-tags] [--note] [--clear-note]`：至少一项；`--tag` 为整体替换，`--tag` 与 `--clear-tags` 互斥，`--note` 与 `--clear-note` 互斥；已完成任务禁止改 `--due`（`TASK_DONE`）。返回 `{"task":Task}`。
- `done <id>` / `undo <id>`：幂等；已是目标状态时不写入、不更新时间戳。
- `reschedule <id> <时间>`：只改到期日；已完成任务报 `TASK_DONE`。
- `delete <id>`：永久删除，返回 `{"deleted":Task}`；没有撤销令牌、延迟删除或回收站。

`Task`：

```json
{"id":12,"title":"写周报","due":"2026-12-24","priority":1,"tags":["工作"],"note":"周五前同步","done":false,"completedAt":null,"createdAt":"2026-12-23T17:20:00+08:00","updatedAt":"2026-12-23T17:20:00+08:00"}
```

时间字段为带本地时区偏移的 ISO 8601；`completedAt` 未完成时为 `null`。`due` 为本地日历日 `YYYY-MM-DD`。

### list

```text
todo list [--state open|done] [--tag 标签] [--query 文本] [--done-from YYYY-MM-DD] [--done-to YYYY-MM-DD] [--limit 1..200] [--cursor 游标]
```

命令前可加 `--project <名称或ID>` 或 `--db <路径>` 覆盖本地库；什么都不加就用最近的 `.todo/todo.db`。

- `state` 默认 `open`。`open` 按到期日升序 → 优先级升序 → ID 升序；`done` 按完成时间倒序 → ID 倒序。返回 `{"items":[Task],"nextCursor":string|null}`。
- `--tag` 精确匹配；`--query` 忽略大小写匹配标题、备注、标签及 `#标签`。
- `--done-from/--done-to` 含边界，只能与 `--state done` 一起使用，否则 `INVALID_ARGUMENT`；开始晚于结束报 `INVALID_DATE`。
- 游标绑定 `state/tag/query/doneFrom/doneTo`；改筛选条件、伪造或损坏游标报 `INVALID_CURSOR`。
- `--limit` 必须在 1 到 200 之间。

### view

```text
todo view
todo --project <名称或ID> view
todo --db <路径> view
```

- 不带选择器：使用最近的 `.todo/todo.db`，未登记则先登记再开窗。
- `--db` 是未登记的合法 v2 库：先登记（名称取库内显示名；重名追加 `（2）`），再开窗。
- 应用未运行：冷启动并只打开该项目窗口。应用已运行：已有该项目窗口（含最小化、被系统隐藏、在其他虚拟桌面）则还原聚焦，返回 `outcome:"focused"`；否则复用空状态窗或新开窗，返回 `opened`。不产生重复窗口。
- 返回：`{"outcome":"opened|focused","project":{...},"registered":true}`。
- 找不到桌面端或启动失败：`VIEW_FAILED`（5），`details.expected` 给出期望路径；已登记的合法项目保留登记。`--project` 指向的登记文件丢失报 `DB_NOT_FOUND`（5）。

## 4. 输出信封与错误

- 成功：stdout 恰好一行紧凑 UTF-8 JSON（无缩进、无日志、无 BOM），`{"ok":true,"data":...}`，退出码 0，stderr 为空。
- 失败：stdout 为空，stderr 恰好一行 `{"ok":false,"error":{"code":"...","message":"中文说明","details":{...}}}`。
- launcher 层错误遵守同一信封：`BINARY_NOT_FOUND` / `LAUNCH_FAILED`，`details.searched` 列出查找过的候选位置，退出码 5。
- `--help` / `--version` 是纯文本并退出 0。

| 退出码 | 含义 | 错误码 |
| --- | --- | --- |
| 0 | 成功 | — |
| 2 | 用法或参数校验 | `USAGE`、`TITLE_EMPTY`、`INVALID_TITLE`、`INVALID_DATE`、`INVALID_PRIORITY`、`INVALID_TAG`、`NO_CHANGES`、`CONFLICTING_FLAGS`、`INVALID_ARGUMENT`、`INVALID_CURSOR` |
| 3 | 目标不存在 | `PROJECT_NOT_FOUND`、`TASK_NOT_FOUND` |
| 4 | 状态冲突 / 可重试忙 | `TASK_DONE`、`DB_BUSY`、`PROJECT_OPEN`、`PROJECT_OPEN_OTHER`、`PROJECT_NAME_CONFLICT` |
| 5 | 文件、数据库、开窗或启动器失败 | `DB_NOT_FOUND`、`NOT_A_TODO_DB`、`SCHEMA_TOO_NEW`、`DB_CORRUPT`、`READ_ONLY`、`WRITE_FAILED`、`REGISTRY_CORRUPT`、`PROJECT_PATH_EXISTS`、`INVALID_PATH`、`DUPLICATE_PROJECT`、`TRASH_FAILED`、`VIEW_FAILED`、`FILE_IO`、`MIGRATION_FAILED`、`BINARY_NOT_FOUND`、`LAUNCH_FAILED` |
| 1 | 未预期内部错误 | `INTERNAL` |

## 5. 桌面端

### 多窗口与路由

- 一个窗口只绑定一个项目；**一个项目最多一个窗口**；`projectId = null` 的空状态窗口全应用最多一个，且只在没有其他窗口时出现。
- 切换器点未打开项目：当前窗口改绑；点已在另一窗打开的项目：只还原并聚焦那扇窗，当前窗不变。
- 新建、打开 `.db`、`view`、托盘最近项目：打开或聚焦项目自己的窗口；有空状态窗则复用，否则新开。
- 关闭窗口即销毁并释放绑定；关掉最后一扇窗后应用留在托盘，不再询问或提示。
- 冷启动只恢复登记表中的上次活动项目窗口；上次项目文件丢失时打开空状态窗。第二次普通启动聚焦最近活动窗口，不新开窗。
- 退出只在托盘菜单；有未保存编辑弹窗时先汇总确认。关闭带脏编辑的窗口会先在编辑弹窗内确认放弃。

### 看板与任务操作

- 自绘标题栏：项目切换器、拖拽区、管理项目、最小化/最大化/关闭；双击拖拽区最大化，保留系统贴边与 Snap Layouts。
- 看板：逾期 / 今天 / 已完成面板 + 深色“接下来”侧栏；状态筛选“全部 / 待办 / 已完成”；标签单选精确筛选；搜索当前项目。`已完成` 含今日完成与更早历史，历史每批 30 条，游标与筛选绑定。
- 标签、搜索、状态都由 `todo-core` 查询；前端不自行重算“今天”或统计。`stats` 始终未筛选，筛选后的面板计数为当前显示条数。
- 添加栏：默认今天、P2；标题必填；标签/备注折叠在“详情”。成功后清标题与备注，保留优先级、日期、标签并显示“重置”。标题内 `Enter` 添加；标签输入内 `Enter` 只提交标签。
- 编辑弹窗：可改标题、优先级、标签、备注；未完成任务可改到期日；已完成任务先撤销完成再改期。有脏数据时关闭先在底栏原地确认，不叠第二层弹窗。
- 删除任务：确认弹窗后永久删除，无撤销令牌。完成/撤销、改期、编辑均等待后端提交成功后再刷新界面；超过 150ms 显示处理中。
- 所有项目写入在同一 SQLite 事务内递增 `revision`；后端线程每约 1.2 秒检查各打开项目的 `revision` 与本地日期，变化时通知对应窗口刷新并更新托盘。窗口聚焦也会触发一次刷新（后端监听 Focused）。
- 日期相对词（今天/明天/后天）在添加时由后端按本地日期解析；跨天后看板由后端重算。编辑弹窗跨天不关闭，日期字段为绝对日期。

### 项目管理

- 默认新项目目录 `<数据根>/TodoProjects/`；保存对话框可改任意目录，自动补 `.db`；后端以 `create_new` 创建，不覆盖已有文件。重名项目被拒绝。
- 打开 `.db`：校验 `user_version=2`、`meta`、`tasks` 表和项目身份；非待办库、旧版、损坏、版本过高都拒绝且不登记。
- 重命名只改数据库中的显示名，不重命名文件；登记表名称缓存同步更新；已开窗口标题实时刷新。
- 移除登记只对未打开的项目可用；不删除文件。
- 重新定位只对文件丢失的项目显示；选择的文件项目 ID 必须与原登记一致。
- 移入回收站：确认弹窗显示名称、路径、任务数与完成数；使用系统回收站（`trash` crate）。当前窗口的项目可由本窗执行，执行成功后该窗口关闭；在另一窗口打开的项目禁止操作，须先关闭那个窗口；未打开项目可直接执行。回收站失败只报错，不改登记、不降级为永久删除。
- 文件丢失后窗口进入恢复态，保留窗口和标题；可重新定位或关闭。编辑弹窗打开期间若文件丢失，保存会失败并保留输入，不静默丢字（刷新后会退出编辑态）。

### 托盘

- 一个托盘图标跟随“活动项目”：当前聚焦窗口的项目；应用不在前台时保留最后聚焦过的项目窗口；零窗口时无活动项目。切换聚焦、改绑、关闭窗口、文件丢失/恢复、数据变化、换日都会刷新托盘。
- 左键：有窗口则还原并聚焦最近活动窗口；零窗口则打开空状态窗；应用已在前台不额外切换。
- 右键菜单：禁用头两行显示活动项目与今日数字；分隔；“快速添加…（项目名）”；“最近项目”子菜单（最多 5 个 MRU，后缀 `✓` 当前 / `· 已打开` / `· 文件丢失`，丢失且无窗口时禁用）；分隔；“退出今日待办”。
- 快速添加：还原并聚焦活动项目窗口，向其发送 `quick-add` 事件聚焦添加栏。若有编辑/管理/确认弹窗或有脏数据，只把窗口带到前台并提示先处理弹窗，不自动关弹窗。
- 不做：数字角标、独立快速添加小窗、跨项目合计、系统通知/托盘气泡、按窗口列出任务。
- 菜单在签名变化时才重建；数量口径与 `today` 的 `stats` 一致。

### 键盘

`Ctrl+N` 聚焦添加栏；`Ctrl+F` 聚焦搜索；`Ctrl+Shift+P` 打开项目下拉并聚焦筛选（项目超过 7 个时可见）；`Enter` 提交添加；`Ctrl+Enter` 保存编辑；`Esc` 逐层关闭弹窗/下拉/清除搜索或标签；标题栏双击最大化。没有单字母任务快捷键。

## 6. 数据模型

### 项目数据库（`PRAGMA user_version = 2`）

```sql
CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;
-- keys: project_id (uuid), name, created_at, revision

CREATE TABLE tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  title TEXT NOT NULL CHECK (length(trim(title)) > 0),
  due_date TEXT NOT NULL,          -- YYYY-MM-DD
  priority INTEGER NOT NULL DEFAULT 2 CHECK (priority IN (1, 2, 3)),
  tags TEXT NOT NULL DEFAULT '',   -- 逗号分隔，已去 #、去重
  note TEXT NOT NULL DEFAULT '',
  done INTEGER NOT NULL DEFAULT 0 CHECK (done IN (0, 1)),
  completed_at TEXT,               -- ISO 8601 带偏移；未完成为 NULL
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE INDEX idx_tasks_open_due ON tasks (done, due_date);
CREATE INDEX idx_tasks_completed ON tasks (completed_at);
```

- 保持 `journal_mode=DELETE`，不开 WAL；常态就是一个 `.db` 文件，可直接复制/移动。复制或移动后项目身份由库内 `project_id` 保持；同一 ID 登记到第二个路径会被拒绝。
- 仓库本地库 `.todo/todo.db` 与任意位置的项目库格式完全相同；`init` 只是按约定地点创建它。桌面端可通过“打开”选中它，`view` 会自动登记它。
- 连接设置 `busy_timeout=5000`，写事务短小；`DB_BUSY` 返回错误不静默重试。
- 不兼容 v1 待办库。旧库不通过程序打开；迁移只作为一次性运维操作完成。

### 登记表（`<数据根>/registry.json`）

```json
{
  "version": 1,
  "activeProjectId": "uuid 或 null",
  "projects": [{"id":"uuid","name":"显示名缓存","path":"绝对路径","lastOpenedAt":"ISO 8601"}],
  "openProjectIds": ["uuid"]
}
```

- 由桌面端与 CLI `view` 写入；名称以数据库 `meta.name` 为准，登记表里的 `name` 只用于文件丢失时展示。`init` 与普通命令不写登记表。
- `openProjectIds` 在每次窗口绑定/解绑/聚焦时同步，供 CLI `projects.isOpen` 使用；应用下次启动会按实际窗口重写。
- 原子写入：同目录临时文件 → `sync_all` → 原子替换。文件损坏报 `REGISTRY_CORRUPT` 并保留原文件，不自动重置。
- 界面主题偏好（`system` / `light` / `dark`，默认 `system`）存在 WebView 的 `localStorage["todotoday.theme"]`，由前端 `useTheme` 应用到 `<html class="dark">` 与 `colorScheme`；同源窗口通过 `storage` 事件与 Tauri 前端事件 `theme-changed` 同步，不改动数据目录，也不需要 Tauri 命令。
- `desktop.lock` 由桌面端进程独占持有（退出或崩溃时由系统自动释放）；`view` 先试锁判断桌面端是否真的在运行，再结合 `openProjectIds` 决定返回 `opened` 还是 `focused`，因此不会把崩溃后残留的登记误报为已聚焦。
- Windows 上 `view` 通过 `ShellExecuteW` 拉起桌面端，不继承调用方的 stdio 管道，`todo view | ...` 会立即返回。

## 7. 排障

| 现象 | 处理 |
| --- | --- |
| `BINARY_NOT_FOUND` | 确认技能目录内有 `bin/todo.exe`（重新完整解压发布包，保持 `todo/` 目录名和结构），或设置 `TODO_BIN` 指向可执行文件 |
| `LAUNCH_FAILED` | `TODO_BIN` 或技能内的程序无法执行：检查文件是否完整、是否有执行权限 |
| `view` 报 `VIEW_FAILED` | 确认 `todo-desktop.exe` 与 `todo.exe` 同目录，或设置 `TODO_DESKTOP_EXE` |
| 命令报 `USAGE`（无选择器） | 当前目录及上级没有 `.todo/todo.db`：在仓库根执行 `todo init`，或用 `--project` / `--db`；选择器必须写在子命令前且只能给一个；用 `todo projects` 查名称 |
| `init` 报 `PROJECT_PATH_EXISTS` | 当前仓库已有 `.todo/todo.db`，不会覆盖；直接使用它，或换一个仓库 |
| 桌面窗口不刷新 CLI 修改 | 后端约 1.2 秒内监听到 `revision` 变化；窗口重新聚焦也会刷新。超过数秒未更新时重开窗口并保留日志 |
| 关闭窗口后找不到应用 | 应用留在托盘；左键托盘图标恢复最近窗口，右键“退出今日待办”才真正退出 |
| 托盘显示“尚未选择项目/没有打开的项目” | 关掉最后一扇窗后应用仍在托盘，数字与快速添加不可用是预期行为；左键打开项目列表 |
| 项目文件丢失 | 在恢复窗口或“管理项目”里重新定位；文件回到原路径会自动恢复 |
| 无法打开某个 `.db` | 仅支持当前 schema v2 的待办库；旧版、非待办库、损坏或更新版本的库都拒绝，不会自动转换 |
| 中文项目名/路径 | 用 shell 原生引号传参；JSON 输出始终为 UTF-8 |
| 想换数据位置 | 设置 `TODO_HOME` 会让桌面端与 CLI 同时换根目录；日常迁移直接复制整个 `TodoToday` 目录后改登记路径 |

## 8. 验证口径

源码仓库用 `pnpm verify`：`cargo fmt --check` → `cargo clippy --workspace --all-targets -D warnings` → `cargo test --workspace` → 技能检查（frontmatter、相对链接、launcher 语法、CLI 子命令与技能文档一致）→ launcher 单元测试 → 前端 Vitest → 前端类型检查与 Vite 构建。`pnpm release` 自动先构建再产出 `dist-release/todo-v<版本>-windows-x64.zip` 与 `SHA256SUMS.txt`（加 `--skip-build` 可复用已有 `bin/`）。

发布包冒烟：解压 zip 后，在临时仓库里用 `sh todo/scripts/todo.sh` 依次执行 `init → add → today → list → done`，确认 stdout 为单行 JSON、退出码正确，且 `view` 能找到与 `todo.exe` 同目录的 `todo-desktop.exe`。
