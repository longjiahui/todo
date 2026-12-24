# Todo 技能安装说明

## 发布包内容

Windows x64 技能包 `todo-v<版本>-windows-x64.zip` 解压后是一个 `todo/` 目录，技能自带 CLI 与桌面端：

```text
todo/
├── SKILL.md            # 技能说明（给 agent 看）
├── REFERENCE.md        # 完整命令、数据模型与排障手册
├── INSTALL.md          # 本文件
├── scripts/
│   └── todo.sh         # 跨平台 launcher（不需要 Node）
└── bin/
    ├── todo.exe        # CLI（技能自带）
    └── todo-desktop.exe # 桌面端
```

另提供桌面端安装包 `TodoToday_<版本>_x64-setup.exe`，双击安装即可从开始菜单启动（不弹出控制台窗口）。

## 安装

1. 解压 zip，把整个 `todo/` 目录原样放到你的技能目录（例如全局 skills 目录，或某个项目下的技能目录）。技能目录自带 `bin/todo.exe`，不依赖 PATH 或上级目录。
2. **目录名保持 `todo`**，不要打散文件；技能 ID 与 `SKILL.md` 里的 `name` 都是 `todo`。
3. 不需要安装 Node，不需要配置 PATH。Windows 上 launcher 需要 POSIX sh，用 Git Bash（OpenCode 在 Windows 上的 bash 即基于它）。
4. 需要桌面看板时，运行安装包 `TodoToday_<版本>_x64-setup.exe`；也可以直接运行技能内的 `bin/todo-desktop.exe`。

## 第一次使用

在需要待办的仓库里（仓库根或任意子目录）：

```bash
sh <技能目录>/todo/scripts/todo.sh init --name "我的项目"
sh <技能目录>/todo/scripts/todo.sh add "写周报" --due tomorrow
sh <技能目录>/todo/scripts/todo.sh today
sh <技能目录>/todo/scripts/todo.sh view
```

- `init` 在最近的 git 仓库根创建 `.todo/todo.db`（找不到 `.git` 时用当前目录）；已存在时报 `PROJECT_PATH_EXISTS`，不会覆盖。
- `init` 不改 `.gitignore`。要团队共享就把 `.todo/todo.db` 提交进 git（SQLite 是二进制，合并冲突需人工保留一份）；只在本机使用就把 `.todo/` 加进 `.gitignore`。
- 之后在仓库任意子目录不带选择器执行命令，会自动使用最近的 `.todo/todo.db`；遇到 `.git` 边界停止，不会向上借用父仓库的库。

## 不使用本地库

- 已登记项目：`sh <技能目录>/todo/scripts/todo.sh projects` 查看，然后 `--project <名称或ID> <命令>`。
- 任意外部 `.db`：`--db <路径> <命令>`。
- 只有 `view` 会把未登记的合法库登记进应用数据目录的 `registry.json`；普通命令不登记。

## 不用 sh 直接运行

也可以直接调用二进制：

```text
todo\bin\todo.exe --help
todo\bin\todo.exe init
todo\bin\todo-desktop.exe
```

`view` 会在 `todo.exe` 同目录查找 `todo-desktop.exe`；单独移动 exe 时用 `TODO_DESKTOP_EXE` 指定桌面端路径。

## 环境变量

| 变量 | 作用 |
| --- | --- |
| `TODO_BIN` | 强制 launcher 使用指定的 CLI 可执行文件；设置了就必须存在且可执行，失败不降级 |
| `TODO_DESKTOP_EXE` | 指定 `view` 启动的桌面端路径 |
| `TODO_HOME` | 覆盖应用数据根目录（默认 `%APPDATA%\TodoToday`，测试隔离用） |

## 常见问题

- **`BINARY_NOT_FOUND`**：技能目录里缺少 `bin/todo.exe`（技能自带 CLI）。重新安装完整技能目录并保持 `todo/` 结构，或设置 `TODO_BIN`。
- **`LAUNCH_FAILED`**：`TODO_BIN` 或技能内程序无法执行，检查文件完整性与权限。
- **`VIEW_FAILED`**：`todo-desktop.exe` 不在 `todo.exe` 同目录，或桌面端启动失败；设置 `TODO_DESKTOP_EXE` 或重新解压完整包。
- **无选择器报 `USAGE`**：当前目录及上级没有 `.todo/todo.db`。在仓库根执行 `init`，或使用 `--project` / `--db`。
- **桌面端要求**：Windows 10/11 自带 WebView2；目前发布包只覆盖 Windows x64。

## 升级

用新版本的 `todo/` 整个替换旧技能目录即可。仓库里的 `.todo/todo.db` 与 `%APPDATA%\TodoToday` 下的登记表不受影响；数据库 schema 不兼容时程序会拒绝打开而不会自动转换。
