use clap::{error::ErrorKind, Parser, Subcommand};
use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
#[cfg(not(windows))]
use std::process::{Command as ProcessCommand, Stdio};
use todo_core::*;

type Result<T> = std::result::Result<T, TodoError>;

#[derive(Parser, Debug)]
#[command(
    name = "todo",
    version,
    about = "项目级待办：全 JSON 输出，默认使用最近的 .todo/todo.db",
    disable_help_subcommand = true
)]
struct Cli {
    /// 已登记项目的显示名或 ID
    #[arg(long, value_name = "名称或ID")]
    project: Option<String>,
    /// 任意外部 .db 文件；普通命令不登记，view 会登记合法库
    #[arg(long, value_name = "路径")]
    db: Option<String>,
    #[command(subcommand)]
    command: SubCommand,
}

#[derive(Subcommand, Debug)]
enum SubCommand {
    /// 列出已登记项目（不接受选择器）
    Projects,
    /// 在当前仓库根目录创建 .todo/todo.db（不接受选择器，不登记）
    Init {
        #[arg(long, value_name = "名称")]
        name: Option<String>,
    },
    /// 当前项目的今日板原始数据
    Today,
    /// 添加一条任务
    Add {
        title: String,
        #[arg(long, default_value = "today", value_name = "时间")]
        due: String,
        #[arg(long, default_value_t = 2, value_name = "1|2|3")]
        priority: i64,
        #[arg(long = "tag", value_name = "标签")]
        tags: Vec<String>,
        #[arg(long, value_name = "文本")]
        note: Option<String>,
    },
    /// 编辑任务字段（至少一项）
    Edit {
        id: i64,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        due: Option<String>,
        #[arg(long)]
        priority: Option<i64>,
        #[arg(long = "tag", value_name = "标签")]
        tags: Vec<String>,
        #[arg(long)]
        clear_tags: bool,
        #[arg(long)]
        note: Option<String>,
        #[arg(long)]
        clear_note: bool,
    },
    /// 标记完成（幂等）
    Done { id: i64 },
    /// 撤销完成（幂等）
    Undo { id: i64 },
    /// 只改到期日
    Reschedule { id: i64, due: String },
    /// 永久删除任务
    Delete { id: i64 },
    /// 查询任务，open 为未完成，done 为历史
    List {
        #[arg(long, default_value = "open", value_name = "open|done")]
        state: String,
        #[arg(long, value_name = "标签")]
        tag: Option<String>,
        #[arg(long, value_name = "文本")]
        query: Option<String>,
        #[arg(long, value_name = "YYYY-MM-DD")]
        done_from: Option<String>,
        #[arg(long, value_name = "YYYY-MM-DD")]
        done_to: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: u32,
        #[arg(long)]
        cursor: Option<String>,
    },
    /// 打开或聚焦项目窗口（未登记的合法 --db 会自动登记）
    View,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectsData {
    projects: Vec<ProjectRow>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectRow {
    id: String,
    name: String,
    path: String,
    last_opened_at: Option<String>,
    last_active: bool,
    is_open: bool,
    exists: bool,
}

#[derive(Serialize)]
struct ViewData {
    outcome: &'static str,
    project: ProjectRef,
    registered: bool,
}

fn resolve_context(cli: &Cli) -> Result<(PathBuf, ProjectRef)> {
    if cli.command_is_projects() {
        return Err(TodoError::new("USAGE", "projects 不接受 --project 或 --db"));
    }
    let root = app_root();
    let is_view = matches!(cli.command, SubCommand::View);
    match (&cli.project, &cli.db) {
        (Some(_), Some(_)) => Err(TodoError::new("USAGE", "--project 与 --db 只能指定一个")),
        (None, None) => {
            let path = find_local_db().ok_or_else(|| {
                TodoError::new(
                    "USAGE",
                    "当前目录及上级没有 .todo/todo.db；请先运行 todo init，或使用 --project <名称或ID> / --db <路径>；用 todo projects 查看已登记项目",
                )
            })?;
            let pref = resolve_existing_db(&root, &path, is_view)?;
            Ok((path, pref))
        }
        (Some(sel), None) => {
            let pref = resolve_project_selector(&root, sel)?;
            Ok((PathBuf::from(&pref.path), pref))
        }
        (None, Some(raw)) => {
            let path = absolute_from_cwd(raw);
            let pref = resolve_existing_db(&root, &path, is_view)?;
            Ok((path, pref))
        }
    }
}

fn resolve_existing_db(root: &Path, path: &Path, register: bool) -> Result<ProjectRef> {
    validate_db(path)?;
    if register {
        register_existing(root, path).map_err(|e| {
            if e.code == "DUPLICATE_PROJECT" {
                e
            } else {
                TodoError::new("VIEW_FAILED", format!("{}：{}", e.code, e.message))
            }
        })
    } else {
        project_ref(path)
    }
}

/// Walk up from cwd looking for `.todo/todo.db`; stop at the first git boundary.
fn find_local_db() -> Option<PathBuf> {
    let start = std::env::current_dir().ok()?;
    let mut dir = start.as_path();
    loop {
        let candidate = dir.join(".todo").join("todo.db");
        if candidate.is_file() {
            return Some(candidate);
        }
        if dir.join(".git").exists() {
            return None;
        }
        dir = dir.parent()?;
    }
}

fn find_git_root_from(start: &Path) -> Option<PathBuf> {
    let mut dir = start;
    loop {
        if dir.join(".git").exists() {
            return Some(dir.to_path_buf());
        }
        dir = dir.parent()?;
    }
}

fn default_project_name(repo_root: &Path) -> String {
    let raw = repo_root
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::trim)
        .unwrap_or("");
    if raw.is_empty() {
        return "我的待办".to_string();
    }
    raw.chars().take(80).collect()
}

fn init_project(name: Option<&str>) -> Result<serde_json::Value> {
    let cwd = std::env::current_dir()
        .map_err(|e| TodoError::new("FILE_IO", format!("无法获取当前目录：{e}")))?;
    let repo_root = find_git_root_from(&cwd).unwrap_or_else(|| cwd.clone());
    let db_path = PathBuf::from(clean_path(&repo_root.join(".todo").join("todo.db")));
    if db_path.exists() {
        return Err(TodoError::with_details(
            "PROJECT_PATH_EXISTS",
            "当前仓库已经初始化：.todo/todo.db 已存在，未覆盖",
            serde_json::json!({"path": db_path.to_string_lossy()}),
        ));
    }
    let name = match name {
        Some(raw) => validate_project_name(raw)?,
        None => validate_project_name(&default_project_name(&repo_root))?,
    };
    create_db_file(&db_path, &name)?;
    let pref = project_ref(&db_path)?;
    let path = db_path.to_string_lossy().to_string();
    Ok(serde_json::json!({ "project": pref, "path": path, "created": true }))
}

impl Cli {
    fn command_is_projects(&self) -> bool {
        matches!(self.command, SubCommand::Projects)
    }
}

fn absolute_from_cwd(raw: &str) -> PathBuf {
    let p = PathBuf::from(raw);
    if p.is_absolute() {
        p
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    }
}

fn desktop_exe() -> Result<PathBuf> {
    if let Ok(custom) = std::env::var("TODO_DESKTOP_EXE") {
        if !custom.trim().is_empty() {
            return Ok(PathBuf::from(custom));
        }
    }
    let exe = std::env::current_exe()
        .map_err(|e| TodoError::new("VIEW_FAILED", format!("无法定位当前程序：{e}")))?;
    let dir = exe
        .parent()
        .ok_or_else(|| TodoError::new("VIEW_FAILED", "无法定位当前程序目录"))?;
    let name = if cfg!(windows) {
        "todo-desktop.exe"
    } else {
        "todo-desktop"
    };
    Ok(dir.join(name))
}

#[cfg(windows)]
fn spawn_desktop(exe: &std::path::Path, project_id: &str) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    fn wide(s: &std::ffi::OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }
    let verb = wide(std::ffi::OsStr::new("open"));
    let file = wide(exe.as_os_str());
    let params = wide(std::ffi::OsStr::new(&format!(
        "--open-project-id {project_id}"
    )));
    // ShellExecute does not inherit the caller's stdout/stderr pipe, so `todo view | ...`
    // returns immediately instead of waiting for the GUI process to exit.
    let rc = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if (rc as isize) > 32 {
        Ok(())
    } else {
        Err(TodoError::new(
            "VIEW_FAILED",
            format!("无法启动桌面端（ShellExecute 返回 {}）", rc as isize),
        ))
    }
}

#[cfg(not(windows))]
fn spawn_desktop(exe: &std::path::Path, project_id: &str) -> Result<()> {
    ProcessCommand::new(exe)
        .arg("--open-project-id")
        .arg(project_id)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| TodoError::new("VIEW_FAILED", format!("无法启动桌面端：{e}")))
}

fn launch_view(cli: &Cli) -> Result<ViewData> {
    let root = app_root();
    let (db_path, mut pref) = resolve_context(cli)?;
    let registered_before = {
        let reg = load_registry(&root)?;
        reg.projects.iter().any(|p| p.id == pref.id)
    };
    let _ = registered_before;
    let app_running = desktop_is_running(&root);
    let was_open = app_running
        && load_registry(&root)
            .map(|r| r.open_project_ids.iter().any(|x| x == &pref.id))
            .unwrap_or(false);
    let exe = desktop_exe()?;
    if !exe.exists() {
        return Err(TodoError::with_details(
            "VIEW_FAILED",
            "找不到桌面端程序。请确认发布包中的 todo-desktop.exe 与 todo.exe 位于同一目录，或设置 TODO_DESKTOP_EXE",
            serde_json::json!({"expected": exe.to_string_lossy()}),
        ));
    }
    if let Some(path) = pref.path.strip_prefix("\\\\?\\") {
        pref.path = path.to_string();
    }
    let _ = db_path;
    spawn_desktop(&exe, &pref.id)?;
    Ok(ViewData {
        outcome: if was_open { "focused" } else { "opened" },
        project: pref,
        registered: true,
    })
}

fn run(cli: &Cli) -> Result<serde_json::Value> {
    let root = app_root();
    match &cli.command {
        SubCommand::Init { name } => {
            if cli.project.is_some() || cli.db.is_some() {
                return Err(TodoError::new("USAGE", "init 不接受 --project 或 --db"));
            }
            init_project(name.as_deref())
        }
        SubCommand::Projects => {
            if cli.project.is_some() || cli.db.is_some() {
                return Err(TodoError::new("USAGE", "projects 不接受 --project 或 --db"));
            }
            let rows = list_projects(&root)?
                .into_iter()
                .map(|p| ProjectRow {
                    id: p.id,
                    name: p.name,
                    path: p.path,
                    last_opened_at: p.last_opened_at,
                    last_active: p.last_active,
                    is_open: p.is_open,
                    exists: p.exists,
                })
                .collect();
            Ok(serde_json::to_value(ProjectsData { projects: rows }).unwrap())
        }
        SubCommand::View => Ok(serde_json::to_value(launch_view(cli)?).unwrap()),
        SubCommand::Today => {
            let (path, _) = resolve_context(cli)?;
            let board = quick_board(&path, today_local())?;
            Ok(serde_json::to_value(board).unwrap())
        }
        SubCommand::Add {
            title,
            due,
            priority,
            tags,
            note,
        } => {
            let (path, _) = resolve_context(cli)?;
            let mut conn = open_db(&path)?;
            let task = create_task(
                &mut conn,
                NewTask {
                    title: title.clone(),
                    due: Some(due.clone()),
                    priority: Some(*priority),
                    tags: tags.clone(),
                    note: note.clone(),
                },
                today_local(),
            )?;
            Ok(serde_json::json!({ "task": task }))
        }
        SubCommand::Edit {
            id,
            title,
            due,
            priority,
            tags,
            clear_tags,
            note,
            clear_note,
        } => {
            let (path, _) = resolve_context(cli)?;
            if *clear_tags && !tags.is_empty() {
                return Err(TodoError::new(
                    "CONFLICTING_FLAGS",
                    "--tag 与 --clear-tags 不能同时使用",
                ));
            }
            if *clear_note && note.is_some() {
                return Err(TodoError::new(
                    "CONFLICTING_FLAGS",
                    "--note 与 --clear-note 不能同时使用",
                ));
            }
            let patch = TaskPatch {
                title: title.clone(),
                due: due.clone(),
                priority: *priority,
                tags: if *clear_tags {
                    Some(vec![])
                } else if !tags.is_empty() {
                    Some(tags.clone())
                } else {
                    None
                },
                note: if *clear_note {
                    Some(String::new())
                } else {
                    note.clone()
                },
            };
            if patch.title.is_none()
                && patch.due.is_none()
                && patch.priority.is_none()
                && patch.tags.is_none()
                && patch.note.is_none()
            {
                return Err(TodoError::new("NO_CHANGES", "至少指定一个要修改的字段"));
            }
            let mut conn = open_db(&path)?;
            let task = update_task(&mut conn, *id, patch, today_local())?;
            Ok(serde_json::json!({ "task": task }))
        }
        SubCommand::Done { id } => {
            let (path, _) = resolve_context(cli)?;
            let mut conn = open_db(&path)?;
            let task = set_done(&mut conn, *id, true)?;
            Ok(serde_json::json!({ "task": task }))
        }
        SubCommand::Undo { id } => {
            let (path, _) = resolve_context(cli)?;
            let mut conn = open_db(&path)?;
            let task = set_done(&mut conn, *id, false)?;
            Ok(serde_json::json!({ "task": task }))
        }
        SubCommand::Reschedule { id, due } => {
            let (path, _) = resolve_context(cli)?;
            let mut conn = open_db(&path)?;
            let task = reschedule_task(&mut conn, *id, due, today_local())?;
            Ok(serde_json::json!({ "task": task }))
        }
        SubCommand::Delete { id } => {
            let (path, _) = resolve_context(cli)?;
            let mut conn = open_db(&path)?;
            let deleted = delete_task(&mut conn, *id)?;
            Ok(serde_json::json!({ "deleted": deleted }))
        }
        SubCommand::List {
            state,
            tag,
            query,
            done_from,
            done_to,
            limit,
            cursor,
        } => {
            let (path, _) = resolve_context(cli)?;
            if *limit == 0 || *limit > 200 {
                return Err(TodoError::new(
                    "INVALID_ARGUMENT",
                    "--limit 必须在 1 到 200 之间",
                ));
            }
            let conn = open_db(&path)?;
            let page = list_tasks(
                &conn,
                &ListFilter {
                    state: Some(state.clone()),
                    tag: tag.clone(),
                    query: query.clone(),
                    done_from: done_from.clone(),
                    done_to: done_to.clone(),
                    limit: Some(*limit),
                    cursor: cursor.clone(),
                },
                today_local(),
            )?;
            Ok(serde_json::to_value(page).unwrap())
        }
    }
}

fn write_stdout(value: &serde_json::Value) -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    serde_json::to_writer(&mut out, value)?;
    out.write_all(b"\n")
}

fn write_error(err: &TodoError) -> ExitCode {
    let payload = serde_json::json!({ "ok": false, "error": { "code": err.code, "message": err.message, "details": err.details } });
    let mut errout = std::io::stderr().lock();
    let _ = serde_json::to_writer(&mut errout, &payload);
    let _ = errout.write_all(b"\n");
    ExitCode::from(err.exit_code() as u8)
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            if matches!(
                err.kind(),
                ErrorKind::DisplayHelp | ErrorKind::DisplayVersion
            ) {
                let _ = err.print();
                return ExitCode::SUCCESS;
            }
            let e = TodoError::new(
                "USAGE",
                err.to_string()
                    .lines()
                    .next()
                    .unwrap_or("参数错误")
                    .to_string(),
            );
            return write_error(&e);
        }
    };
    match run(&cli) {
        Ok(data) => {
            let envelope = serde_json::json!({ "ok": true, "data": data });
            match write_stdout(&envelope) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => write_error(&TodoError::new("INTERNAL", format!("写入输出失败：{e}"))),
            }
        }
        Err(e) => write_error(&e),
    }
}
