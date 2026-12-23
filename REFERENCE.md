# Todo 参考手册

## 命令前缀

在项目根目录执行：

```bash
python .opencode/skills/todo/scripts/todo.py <命令> [参数]
```

没有子命令时等价于 `today`。Windows 上若 `python` 不可用，把 `python` 换成 `py -3`。

## 命令速查

| 命令 | 作用 | 常用参数 |
| --- | --- | --- |
| `today` | 今日视图：逾期 / 今天 / 已完成 + 进度条 | 无 |
| `add` | 添加任务，默认今天、P2 | `标题...`（可多个）、`-d/--date`、`-p/--priority`、`-t/--tag`、`-n/--note` |
| `done` | 标记完成 | `ID...` |
| `undo` | 撤销完成 | `ID...` |
| `mv` / `move` | 改期 | `ID... 日期` |
| `edit` | 修改单条任务 | `ID`、`--title`、`-d`、`-p`、`-t`、`-n` |
| `rm` | 删除（不可恢复） | `ID...` |
| `show` | 单条详情（含完整备注） | `ID` |
| `list` / `ls` | 列表 / 搜索 / 历史 | `--all`、`--done`、`--tag`、`-q/--q`、`--limit`、`--notes` |
| `view` / `board` | 生成 `.todos/board.html` 只读看板快照 | `--no-open` 不自动开浏览器 |

### 日期

- 默认 `today`。
- 支持：`today`、`tomorrow`、`yesterday`、`+N`、`-N`、`YYYY-MM-DD`、`今天`、`明天`、`后天`、`昨天`。
- “周五 / 下周一”等由调用方换算成 `YYYY-MM-DD` 再传，脚本不做自然语言日期解析。
- 逾期任务不会自动顺延；`today` 会一直把它们列在“逾期”区，直到完成或 `mv`。

### 优先级

- `high` / `h` / `p1` / `1` / `高` → **P1**
- `med` / `medium` / `m` / `p2` / `2` / `中` / `normal` → **P2**（默认）
- `low` / `l` / `p3` / `3` / `低` → **P3**

### 标签与备注

- 标签用逗号分隔，自动去掉 `#`、去重：`-t "工作,周报"` 或 `-t "#工作，#周报"`。
- `edit` 时 `-t ""` 清空标签，`-n ""` 清空备注。
- `list --tag 工作` 是精确匹配；`list -q 医保` 搜索标题、备注、标签（支持 `#标签`）。
- `list --limit 0` 显示全部；默认最多 50 条。
- `--notes` 在列表里附带备注摘要（最多 80 字）。

## 输出约定

`today` 示例：

```text
2026-12-22 周二 | 完成 3/8 [####------] 38%

逾期 (2)
  P1  #1  交房租  [逾期 1 天]  #生活
  P2  #2  预约牙医复诊  [逾期 3 天]  #健康

今天 (3)
  P1  #4  回复客户邮件  #工作
  P2  #5  买牛奶和鸡蛋  #生活
  P3  #6  整理桌面和下载文件夹  #生活

已完成 (3)
  [x]  #8  看 30 分钟设计文档  (09:40)  #学习
  [x]  #7  晨跑 3 公里  (08:10)  #健康
  [x]  #3  写周报并同步给团队  (17:30)  #工作

未来 7 天 5 条 | 更晚 1 条
```

- 进度分母 = 逾期未完成 + 今天待办 + 今天已完成；百分比与进度条按此计算。
- “已完成”只列**今天完成**的任务（按完成时间倒序），历史用 `list --done`。
- 逾期区按优先级、再按到期日排序；今天区按优先级排序。
- 失败时退出码非 0，错误写到 stderr：`错误: 找不到任务：#99`。

## 数据与作用域

```text
<当前工作目录>/
├── .opencode/skills/todo/
│   ├── SKILL.md
│   ├── REFERENCE.md
│   ├── assets/board.html        # 看板模板（HTML/CSS）
│   ├── assets/app.js            # 看板脚本（筛选/搜索/标签交互）
│   └── scripts/todo.py          # CLI 与看板生成，仅用 Python 标准库
└── .todos/
    ├── .gitignore               # 内容：* 和 !.gitignore
    ├── todos.db                 # SQLite 数据库（首次运行自动创建）
    └── board.html               # 最近一次 view 生成的只读看板
```

SQLite 表结构（`PRAGMA user_version = 1`）：

```sql
CREATE TABLE tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  title TEXT NOT NULL,
  due_date TEXT NOT NULL,          -- YYYY-MM-DD
  priority INTEGER NOT NULL,       -- 1 高 / 2 中 / 3 低
  tags TEXT NOT NULL DEFAULT '',   -- 逗号分隔，不含 #
  note TEXT NOT NULL DEFAULT '',
  done INTEGER NOT NULL DEFAULT 0,
  completed_at TEXT,               -- 本地时间 YYYY-MM-DD HH:MM:SS
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
```

- `.todos/.gitignore` 默认忽略目录内全部文件，避免个人任务被提交；需要版本化时自行调整。
- 看板每次 `view` 都从数据库重新生成，刷新数据 = 重新运行 `view`；`board.html` 是只读快照，不会写回数据库。
- 备份：复制 `.todos/todos.db`。重置：确认不再需要后删除 `.todos/todos.db`（不可恢复）。
- 移动项目目录时 `.todos` 会一起带走；脚本按运行时的工作目录定位数据。

## 看板定制

- 模板：`.opencode/skills/todo/assets/board.html`；脚本：`.opencode/skills/todo/assets/app.js`。`todo.py` 生成 HTML 时把 JS 内联到 `__TODO_APP_JS__`，把 JSON 数据替换到 `__TODO_DATA_JSON__`，产物仍是单文件、无外部请求。
- 改视觉改 `board.html`，改交互改 `app.js`；改完重新 `view`。
- 配色在模板 `:root`：`--paper`、`--surface`、`--ink`、`--blue`、`--orange`、`--yellow`、`--green`。
- 数据字段：`today`、`weekday`、`date_label`、`day_number`、`month_cn`、`year`、`overdue`、`today_tasks`、`completed_today`、`upcoming_groups`、`stats`、`generated_at`。
- 看板功能：今日进度条（已完成 / 逾期 / 今日待办）、全部/待办/已完成筛选、标题/标签/备注搜索、点标签筛选、接下来（全部未来任务）分组；无外部字体、无 CDN、无网络请求。
- 看板只读：没有添加、勾选、编辑、删除等写操作；所有修改通过 CLI 完成。
- 所有任务内容都经 HTML 转义后渲染，标题/标签/备注里的 `<script>` 不会执行。

## 排障

| 现象 | 处理 |
| --- | --- |
| 终端中文乱码 | 脚本在管道/重定向时输出 UTF-8；在旧版 cmd 交互运行时用 `chcp 65001` 或改用 Windows Terminal |
| `python` 不是命令 | 用 `py -3` 或 `python3` 替代 |
| 看板打开是旧数据 | 重新运行 `view`；`board.html` 是生成时快照 |
| `view` 没弹出浏览器 | 用 `--no-open` 拿路径，手动用浏览器打开或用浏览器工具打开 |
| 数据库被锁 | 等另一个命令结束；脚本设置了 5 秒 busy timeout |
| 想看某条备注 | `show ID`；看板默认展示备注全文，`today` 不展示备注以省 token |
| 想找已完成的历史 | `list --done`（可加 `-q`、`--tag`、`--limit 0`） |
