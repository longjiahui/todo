use crate::date::{
    due_label, local_date_of, now_iso, parse_date, today_local, MONTHS_CN, WEEKDAYS,
};
use crate::error::{db_error, Result, TodoError};
use crate::model::*;
use chrono::{DateTime, Datelike, NaiveDate};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use std::cmp::Reverse;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::time::Duration;

const SCHEMA_VERSION: i64 = 2;
const OLDER_PAGE_SIZE: u32 = 30;

const SCHEMA: &str = r#"
CREATE TABLE meta (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
) WITHOUT ROWID;
CREATE TABLE tasks (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  title TEXT NOT NULL CHECK (length(trim(title)) > 0),
  due_date TEXT NOT NULL,
  priority INTEGER NOT NULL DEFAULT 2 CHECK (priority IN (1, 2, 3)),
  tags TEXT NOT NULL DEFAULT '',
  note TEXT NOT NULL DEFAULT '',
  done INTEGER NOT NULL DEFAULT 0 CHECK (done IN (0, 1)),
  completed_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);
CREATE INDEX idx_tasks_open_due ON tasks (done, due_date);
CREATE INDEX idx_tasks_completed ON tasks (completed_at);
PRAGMA user_version = 2;
"#;

pub fn validate_db(path: &Path) -> Result<()> {
    if !path.exists() {
        return Err(TodoError::new(
            "DB_NOT_FOUND",
            format!("找不到项目文件：{}", path.display()),
        ));
    }
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| match e {
        rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::CannotOpen => {
            TodoError::new(
                "DB_NOT_FOUND",
                format!("无法打开项目文件：{}", path.display()),
            )
        }
        other => db_error(other),
    })?;
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(|_| TodoError::new("DB_CORRUPT", "文件不是有效的待办数据库"))?;
    if version == 0 {
        return Err(TodoError::new(
            "NOT_A_TODO_DB",
            "这个文件不是今日待办数据库",
        ));
    }
    if version > SCHEMA_VERSION {
        return Err(TodoError::new(
            "SCHEMA_TOO_NEW",
            "这个数据库由更新版本的今日待办创建，当前程序无法打开",
        ));
    }
    if version != SCHEMA_VERSION {
        return Err(TodoError::new(
            "NOT_A_TODO_DB",
            "这个数据库是旧版格式，当前版本不再支持直接打开",
        ));
    }
    for table in ["meta", "tasks"] {
        let exists: Option<i64> = conn
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |r| r.get(0),
            )
            .optional()
            .map_err(db_error)?;
        if exists.is_none() {
            return Err(TodoError::new(
                "NOT_A_TODO_DB",
                "这个文件不是今日待办数据库",
            ));
        }
    }
    Ok(())
}

pub fn open_db(path: &Path) -> Result<Connection> {
    validate_db(path)?;
    let conn = Connection::open(path).map_err(db_error)?;
    conn.busy_timeout(Duration::from_millis(5000))
        .map_err(db_error)?;
    Ok(conn)
}

pub fn create_db_file(path: &Path, name: &str) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| TodoError::new("INVALID_PATH", "项目文件路径无效"))?;
    std::fs::create_dir_all(parent)
        .map_err(|e| TodoError::new("FILE_IO", format!("无法创建目录：{e}")))?;
    if path.exists() {
        return Err(TodoError::new(
            "PROJECT_PATH_EXISTS",
            "该位置已有同名文件，请换一个文件名",
        ));
    }
    // create_new guarantees we never overwrite an existing file.
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::AlreadyExists => {
                TodoError::new("PROJECT_PATH_EXISTS", "该位置已有同名文件，请换一个文件名")
            }
            _ => TodoError::new("FILE_IO", format!("无法创建项目文件：{e}")),
        })?;
    let result = (|| -> Result<()> {
        let conn = Connection::open(path).map_err(db_error)?;
        conn.busy_timeout(Duration::from_millis(5000))
            .map_err(db_error)?;
        conn.pragma_update(None, "journal_mode", "DELETE")
            .map_err(db_error)?;
        conn.execute_batch(SCHEMA).map_err(db_error)?;
        let now = now_iso();
        let id = uuid::Uuid::new_v4().to_string();
        let tx = conn.unchecked_transaction().map_err(db_error)?;
        tx.execute(
            "INSERT INTO meta (key, value) VALUES ('project_id', ?1)",
            [id],
        )
        .map_err(db_error)?;
        tx.execute("INSERT INTO meta (key, value) VALUES ('name', ?1)", [name])
            .map_err(db_error)?;
        tx.execute(
            "INSERT INTO meta (key, value) VALUES ('created_at', ?1)",
            [now],
        )
        .map_err(db_error)?;
        tx.execute("INSERT INTO meta (key, value) VALUES ('revision', '0')", [])
            .map_err(db_error)?;
        tx.commit().map_err(db_error)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(path);
    }
    result
}

pub fn read_meta(conn: &Connection) -> Result<HashMap<String, String>> {
    let mut stmt = conn
        .prepare("SELECT key, value FROM meta")
        .map_err(db_error)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(db_error)?;
    let mut out = HashMap::new();
    for row in rows {
        let (k, v) = row.map_err(db_error)?;
        out.insert(k, v);
    }
    Ok(out)
}

pub fn meta_value(conn: &Connection, key: &str) -> Result<String> {
    let value: Option<String> = conn
        .query_row("SELECT value FROM meta WHERE key = ?1", [key], |r| r.get(0))
        .optional()
        .map_err(db_error)?;
    value.ok_or_else(|| TodoError::new("NOT_A_TODO_DB", "数据库缺少项目元数据"))
}

fn revision_of(conn: &Connection) -> Result<i64> {
    let raw = meta_value(conn, "revision")?;
    raw.parse::<i64>()
        .map_err(|_| TodoError::new("DB_CORRUPT", "数据库版本号损坏"))
}

fn bump_revision(tx: &Connection) -> Result<i64> {
    let current = revision_of(tx)? + 1;
    tx.execute(
        "UPDATE meta SET value = ?1 WHERE key = 'revision'",
        [current.to_string()],
    )
    .map_err(db_error)?;
    Ok(current)
}

pub fn project_ref(path: &Path) -> Result<ProjectRef> {
    let conn = open_db(path)?;
    Ok(ProjectRef {
        id: meta_value(&conn, "project_id")?,
        name: meta_value(&conn, "name")?,
        path: path.to_string_lossy().to_string(),
        revision: revision_of(&conn)?,
    })
}

pub fn project_revision(path: &Path) -> Result<i64> {
    let conn = open_db(path)?;
    revision_of(&conn)
}

pub fn set_project_name(path: &Path, name: &str) -> Result<ProjectRef> {
    let name = validate_project_name(name)?;
    let mut conn = open_db(path)?;
    let tx = conn.transaction().map_err(db_error)?;
    tx.execute("UPDATE meta SET value = ?1 WHERE key = 'name'", [&name])
        .map_err(db_error)?;
    bump_revision(&tx)?;
    tx.commit().map_err(db_error)?;
    project_ref(path)
}

pub fn validate_project_name(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(TodoError::new("INVALID_TITLE", "项目名称不能为空"));
    }
    if name.chars().count() > 80 {
        return Err(TodoError::new("INVALID_TITLE", "项目名称不能超过 80 个字"));
    }
    Ok(name.to_string())
}

// ---------------------------------------------------------------------------
// Validation
// ---------------------------------------------------------------------------

fn validate_title(raw: &str) -> Result<String> {
    let title = raw.trim();
    if title.is_empty() {
        return Err(TodoError::new("TITLE_EMPTY", "先写下任务标题"));
    }
    if title.chars().count() > 200 {
        return Err(TodoError::new("INVALID_TITLE", "任务标题不能超过 200 个字"));
    }
    Ok(title.to_string())
}

fn validate_priority(raw: i64) -> Result<i64> {
    if (1..=3).contains(&raw) {
        Ok(raw)
    } else {
        Err(TodoError::new("INVALID_PRIORITY", "优先级只能是 1、2 或 3"))
    }
}

pub fn normalize_tags(raw: &[String]) -> Result<Vec<String>> {
    let mut seen: Vec<String> = Vec::new();
    for part in raw {
        let tag = part.trim().trim_start_matches('#').trim();
        if tag.is_empty() {
            continue;
        }
        if tag.contains(',') || tag.contains('，') || tag.contains(';') || tag.contains('；') {
            return Err(TodoError::new("INVALID_TAG", "单个标签不能包含逗号或分号"));
        }
        if tag.chars().count() > 24 {
            return Err(TodoError::new("INVALID_TAG", "单个标签不能超过 24 个字"));
        }
        if !seen.iter().any(|t| t == tag) {
            seen.push(tag.to_string());
        }
    }
    if seen.len() > 8 {
        return Err(TodoError::new("INVALID_TAG", "一个任务最多 8 个标签"));
    }
    Ok(seen)
}

fn join_tags(tags: &[String]) -> String {
    tags.join(",")
}

fn split_tags(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

// ---------------------------------------------------------------------------
// CRUD
// ---------------------------------------------------------------------------

fn row_to_task(row: &rusqlite::Row<'_>) -> rusqlite::Result<Task> {
    let tags_raw: String = row.get(4)?;
    Ok(Task {
        id: row.get(0)?,
        title: row.get(1)?,
        due: row.get(2)?,
        priority: row.get(3)?,
        tags: split_tags(&tags_raw),
        note: row.get(5)?,
        done: row.get::<_, i64>(6)? != 0,
        completed_at: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn fetch_task(conn: &Connection, id: i64) -> Result<Task> {
    conn.query_row(
        "SELECT id, title, due_date, priority, tags, note, done, completed_at, created_at, updated_at FROM tasks WHERE id = ?1",
        [id],
        row_to_task,
    )
    .optional()
    .map_err(db_error)?
    .ok_or_else(|| TodoError::with_details("TASK_NOT_FOUND", format!("找不到任务：#{id}"), serde_json::json!({"id": id})))
}

pub fn all_tasks(conn: &Connection) -> Result<Vec<Task>> {
    let mut stmt = conn
        .prepare("SELECT id, title, due_date, priority, tags, note, done, completed_at, created_at, updated_at FROM tasks ORDER BY id")
        .map_err(db_error)?;
    let rows = stmt.query_map([], row_to_task).map_err(db_error)?;
    let mut tasks = Vec::new();
    for row in rows {
        tasks.push(row.map_err(db_error)?);
    }
    Ok(tasks)
}

pub fn get_task(conn: &Connection, id: i64) -> Result<Task> {
    fetch_task(conn, id)
}

pub fn create_task(conn: &mut Connection, input: NewTask, base_today: NaiveDate) -> Result<Task> {
    let title = validate_title(&input.title)?;
    let due = parse_date(input.due.as_deref().unwrap_or("today"), base_today)?
        .format("%Y-%m-%d")
        .to_string();
    let priority = validate_priority(input.priority.unwrap_or(2))?;
    let tags = normalize_tags(&input.tags)?;
    let note = input.note.unwrap_or_default().trim().to_string();
    let now = now_iso();
    let tx = conn.transaction().map_err(db_error)?;
    tx.execute(
        "INSERT INTO tasks (title, due_date, priority, tags, note, done, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?6)",
        params![title, due, priority, join_tags(&tags), note, now],
    )
    .map_err(db_error)?;
    let id = tx.last_insert_rowid();
    bump_revision(&tx)?;
    tx.commit().map_err(db_error)?;
    fetch_task(conn, id)
}

pub fn update_task(
    conn: &mut Connection,
    id: i64,
    patch: TaskPatch,
    base_today: NaiveDate,
) -> Result<Task> {
    let existing = fetch_task(conn, id)?;
    let mut title = existing.title.clone();
    let mut due = existing.due.clone();
    let mut priority = existing.priority;
    let mut tags = existing.tags.clone();
    let mut note = existing.note.clone();
    let mut changed = false;

    if let Some(t) = patch.title {
        title = validate_title(&t)?;
        changed = true;
    }
    if let Some(d) = patch.due {
        if existing.done {
            return Err(TodoError::new(
                "TASK_DONE",
                "已完成的任务需要先撤销完成再改期",
            ));
        }
        due = parse_date(&d, base_today)?.format("%Y-%m-%d").to_string();
        changed = true;
    }
    if let Some(p) = patch.priority {
        priority = validate_priority(p)?;
        changed = true;
    }
    if let Some(t) = patch.tags {
        tags = normalize_tags(&t)?;
        changed = true;
    }
    if let Some(n) = patch.note {
        note = n.trim().to_string();
        changed = true;
    }
    if !changed {
        return Err(TodoError::new("NO_CHANGES", "没有需要保存的修改"));
    }
    let now = now_iso();
    let tx = conn.transaction().map_err(db_error)?;
    tx.execute(
        "UPDATE tasks SET title = ?1, due_date = ?2, priority = ?3, tags = ?4, note = ?5, updated_at = ?6 WHERE id = ?7",
        params![title, due, priority, join_tags(&tags), note, now, id],
    )
    .map_err(db_error)?;
    bump_revision(&tx)?;
    tx.commit().map_err(db_error)?;
    fetch_task(conn, id)
}

pub fn set_done(conn: &mut Connection, id: i64, done: bool) -> Result<Task> {
    let existing = fetch_task(conn, id)?;
    if existing.done == done {
        return Ok(existing);
    }
    let now = now_iso();
    let tx = conn.transaction().map_err(db_error)?;
    if done {
        tx.execute(
            "UPDATE tasks SET done = 1, completed_at = ?1, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )
        .map_err(db_error)?;
    } else {
        tx.execute(
            "UPDATE tasks SET done = 0, completed_at = NULL, updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )
        .map_err(db_error)?;
    }
    bump_revision(&tx)?;
    tx.commit().map_err(db_error)?;
    fetch_task(conn, id)
}

pub fn reschedule_task(
    conn: &mut Connection,
    id: i64,
    due_spec: &str,
    base_today: NaiveDate,
) -> Result<Task> {
    let existing = fetch_task(conn, id)?;
    if existing.done {
        return Err(TodoError::new(
            "TASK_DONE",
            "已完成的任务需要先撤销完成再改期",
        ));
    }
    let due = parse_date(due_spec, base_today)?
        .format("%Y-%m-%d")
        .to_string();
    let now = now_iso();
    let tx = conn.transaction().map_err(db_error)?;
    tx.execute(
        "UPDATE tasks SET due_date = ?1, updated_at = ?2 WHERE id = ?3",
        params![due, now, id],
    )
    .map_err(db_error)?;
    bump_revision(&tx)?;
    tx.commit().map_err(db_error)?;
    fetch_task(conn, id)
}

pub fn delete_task(conn: &mut Connection, id: i64) -> Result<Task> {
    let existing = fetch_task(conn, id)?;
    let tx = conn.transaction().map_err(db_error)?;
    tx.execute("DELETE FROM tasks WHERE id = ?1", [id])
        .map_err(db_error)?;
    bump_revision(&tx)?;
    tx.commit().map_err(db_error)?;
    Ok(existing)
}

// ---------------------------------------------------------------------------
// Queries
// ---------------------------------------------------------------------------

fn completed_millis(task: &Task) -> i64 {
    task.completed_at
        .as_deref()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.timestamp_millis())
        .unwrap_or(0)
}

fn due_date(task: &Task) -> NaiveDate {
    NaiveDate::parse_from_str(&task.due, "%Y-%m-%d").unwrap_or_else(|_| today_local())
}

fn matches_query(task: &Task, query_lower: &str) -> bool {
    if query_lower.is_empty() {
        return true;
    }
    let mut hay = format!("{} {}", task.title, task.note).to_lowercase();
    for t in &task.tags {
        hay.push(' ');
        hay.push_str(&t.to_lowercase());
        hay.push_str(" #");
        hay.push_str(&t.to_lowercase());
    }
    hay.contains(query_lower)
}

fn normalize_filter_tag(raw: Option<&str>) -> String {
    raw.unwrap_or("")
        .trim()
        .trim_start_matches('#')
        .trim()
        .to_string()
}

fn hash_parts(parts: &[&str]) -> String {
    let mut h = DefaultHasher::new();
    for p in parts {
        p.hash(&mut h);
        0xffu8.hash(&mut h);
    }
    format!("{:016x}", h.finish())
}

fn make_cursor(offset: usize, hash: &str) -> String {
    format!("{offset}:{hash}")
}

fn parse_cursor(cursor: Option<&str>, expected_hash: &str) -> Result<usize> {
    match cursor {
        None => Ok(0),
        Some(raw) => {
            let (off, hash) = raw
                .split_once(':')
                .ok_or_else(|| TodoError::new("INVALID_CURSOR", "分页游标无效，请重新查询"))?;
            if hash != expected_hash {
                return Err(TodoError::new(
                    "INVALID_CURSOR",
                    "分页游标与当前筛选条件不匹配，请重新查询",
                ));
            }
            off.parse::<usize>()
                .map_err(|_| TodoError::new("INVALID_CURSOR", "分页游标无效，请重新查询"))
        }
    }
}

pub fn list_tasks(
    conn: &Connection,
    filter: &ListFilter,
    base_today: NaiveDate,
) -> Result<TaskPage> {
    let state = filter.state.clone().unwrap_or_else(|| "open".to_string());
    if state != "open" && state != "done" {
        return Err(TodoError::new(
            "INVALID_ARGUMENT",
            "state 只能是 open 或 done",
        ));
    }
    let tag = normalize_filter_tag(filter.tag.as_deref());
    let query = filter.query.as_deref().unwrap_or("").trim().to_lowercase();
    let from_raw = filter
        .done_from
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());
    let to_raw = filter
        .done_to
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());
    if state == "open" && (from_raw.is_some() || to_raw.is_some()) {
        return Err(TodoError::new(
            "INVALID_ARGUMENT",
            "完成日期筛选只能与 --state done 一起使用",
        ));
    }
    let parse_day = |raw: &str| -> Result<NaiveDate> {
        NaiveDate::parse_from_str(raw, "%Y-%m-%d").map_err(|_| {
            TodoError::new(
                "INVALID_DATE",
                format!("日期无效：{raw}（使用 YYYY-MM-DD）"),
            )
        })
    };
    let from = match from_raw {
        Some(s) => Some(parse_day(s)?),
        None => None,
    };
    let to = match to_raw {
        Some(s) => Some(parse_day(s)?),
        None => None,
    };
    if let (Some(f), Some(t)) = (from, to) {
        if f > t {
            return Err(TodoError::new("INVALID_DATE", "开始日期不能晚于结束日期"));
        }
    }
    let limit = filter.limit.unwrap_or(50).clamp(1, 200) as usize;
    let hash = hash_parts(&[
        "list",
        &state,
        &tag,
        &query,
        from.map(|d| d.format("%Y-%m-%d").to_string())
            .as_deref()
            .unwrap_or(""),
        to.map(|d| d.format("%Y-%m-%d").to_string())
            .as_deref()
            .unwrap_or(""),
    ]);
    let offset = parse_cursor(filter.cursor.as_deref(), &hash)?;

    let mut tasks = all_tasks(conn)?;
    tasks.retain(|t| if state == "done" { t.done } else { !t.done });
    if !tag.is_empty() {
        tasks.retain(|t| t.tags.iter().any(|x| x == &tag));
    }
    if !query.is_empty() {
        tasks.retain(|t| matches_query(t, &query));
    }
    if state == "done" && (from.is_some() || to.is_some()) {
        tasks.retain(|t| {
            let Some(day) = t.completed_at.as_deref().and_then(local_date_of) else {
                return false;
            };
            if let Some(f) = from {
                if day < f {
                    return false;
                }
            }
            if let Some(to) = to {
                if day > to {
                    return false;
                }
            }
            true
        });
    }
    if state == "done" {
        tasks.sort_by(|a, b| {
            completed_millis(b)
                .cmp(&completed_millis(a))
                .then(b.id.cmp(&a.id))
        });
    } else {
        tasks.sort_by(|a, b| {
            a.due
                .cmp(&b.due)
                .then(a.priority.cmp(&b.priority))
                .then(a.id.cmp(&b.id))
        });
    }
    let total = tasks.len();
    if offset > total {
        return Ok(TaskPage {
            items: vec![],
            next_cursor: None,
        });
    }
    let items: Vec<Task> = tasks.into_iter().skip(offset).take(limit).collect();
    let next_cursor = if offset + limit < total {
        Some(make_cursor(offset + limit, &hash))
    } else {
        None
    };
    let _ = base_today;
    Ok(TaskPage { items, next_cursor })
}

pub fn today_board(conn: &Connection, base_today: NaiveDate) -> Result<TodayBoard> {
    let mut tasks = all_tasks(conn)?;
    let mut overdue = Vec::new();
    let mut today = Vec::new();
    let mut done = Vec::new();
    for t in tasks.drain(..) {
        if t.done {
            if t.completed_at.as_deref().and_then(local_date_of) == Some(base_today) {
                done.push(t);
            }
        } else {
            let d = due_date(&t);
            if d < base_today {
                overdue.push(t);
            } else if d == base_today {
                today.push(t);
            }
        }
    }
    overdue.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then(a.due.cmp(&b.due))
            .then(a.id.cmp(&b.id))
    });
    today.sort_by(|a, b| a.priority.cmp(&b.priority).then(a.id.cmp(&b.id)));
    done.sort_by(|a, b| {
        completed_millis(b)
            .cmp(&completed_millis(a))
            .then(b.id.cmp(&a.id))
    });
    let stats = build_stats(&overdue, &today, &done);
    Ok(TodayBoard {
        project: project_ref_from_conn(conn, ""),
        date: base_today.format("%Y-%m-%d").to_string(),
        stats,
        overdue,
        today,
        done,
    })
}

fn project_ref_from_conn(conn: &Connection, path: &str) -> ProjectRef {
    ProjectRef {
        id: meta_value(conn, "project_id").unwrap_or_default(),
        name: meta_value(conn, "name").unwrap_or_else(|_| "未命名项目".to_string()),
        path: path.to_string(),
        revision: revision_of(conn).unwrap_or(0),
    }
}

fn build_stats(overdue: &[Task], today: &[Task], done_today: &[Task]) -> Stats {
    let total = (overdue.len() + today.len() + done_today.len()) as u32;
    let done = done_today.len() as u32;
    let percent = if total == 0 {
        0
    } else {
        ((done as u64 * 100 + total as u64 / 2) / total as u64) as u32
    };
    Stats {
        due_today: today.len() as u32,
        overdue: overdue.len() as u32,
        done_today: done,
        total,
        remaining: (overdue.len() + today.len()) as u32,
        percent,
    }
}

fn today_board_data(project: ProjectRef, base_today: NaiveDate) -> TodayBoard {
    TodayBoard {
        project,
        date: base_today.format("%Y-%m-%d").to_string(),
        stats: Stats {
            due_today: 0,
            overdue: 0,
            done_today: 0,
            total: 0,
            remaining: 0,
            percent: 0,
        },
        overdue: vec![],
        today: vec![],
        done: vec![],
    }
}

pub fn board_for_project(project: ProjectRef, base_today: NaiveDate) -> TodayBoard {
    today_board_data(project, base_today)
}

pub fn query_board(path: &Path, query: &BoardQuery, base_today: NaiveDate) -> Result<BoardView> {
    let conn = open_db(path)?;
    let project = project_ref(path)?;
    let status = query.status.clone().unwrap_or_else(|| "all".to_string());
    if !["all", "open", "done"].contains(&status.as_str()) {
        return Err(TodoError::new(
            "INVALID_ARGUMENT",
            "status 只能是 all、open 或 done",
        ));
    }
    let tag = normalize_filter_tag(query.tag.as_deref());
    let query_lower = query.query.as_deref().unwrap_or("").trim().to_lowercase();
    let has_filter = !tag.is_empty() || !query_lower.is_empty();
    let matches = |t: &Task| -> bool {
        (tag.is_empty() || t.tags.iter().any(|x| x == &tag)) && matches_query(t, &query_lower)
    };

    let tasks = all_tasks(&conn)?;
    let mut all_overdue = Vec::new();
    let mut all_today = Vec::new();
    let mut all_done_today = Vec::new();
    let mut all_upcoming = Vec::new();
    let mut all_older = Vec::new();
    for t in tasks {
        if t.done {
            match t.completed_at.as_deref().and_then(local_date_of) {
                Some(day) if day == base_today => all_done_today.push(t),
                Some(day) if day < base_today => all_older.push(t),
                _ => {}
            }
        } else {
            let d = due_date(&t);
            if d < base_today {
                all_overdue.push(t);
            } else if d == base_today {
                all_today.push(t);
            } else {
                all_upcoming.push(t);
            }
        }
    }
    all_overdue.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then(a.due.cmp(&b.due))
            .then(a.id.cmp(&b.id))
    });
    all_today.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then(Reverse(a.id).cmp(&Reverse(b.id)))
    });
    all_done_today.sort_by(|a, b| {
        completed_millis(b)
            .cmp(&completed_millis(a))
            .then(b.id.cmp(&a.id))
    });
    all_older.sort_by(|a, b| {
        completed_millis(b)
            .cmp(&completed_millis(a))
            .then(b.id.cmp(&a.id))
    });
    all_upcoming.sort_by(|a, b| {
        a.due
            .cmp(&b.due)
            .then(a.priority.cmp(&b.priority))
            .then(a.id.cmp(&b.id))
    });

    let stats = build_stats(&all_overdue, &all_today, &all_done_today);
    let older_total_all = all_older.len() as u32;
    let counts = FilterCounts {
        all: stats.total,
        open: stats.remaining,
        done: stats.done_today + older_total_all,
    };

    // Unfiltered tag options from today's board.
    let mut tag_open: HashMap<String, u32> = HashMap::new();
    let mut tag_total: HashMap<String, u32> = HashMap::new();
    for t in all_overdue
        .iter()
        .chain(all_today.iter())
        .chain(all_done_today.iter())
    {
        for tg in &t.tags {
            *tag_total.entry(tg.clone()).or_insert(0) += 1;
            if !t.done {
                *tag_open.entry(tg.clone()).or_insert(0) += 1;
            }
        }
    }
    let mut tag_options: Vec<TagOption> = tag_total
        .iter()
        .map(|(name, total)| TagOption {
            name: name.clone(),
            open_count: *tag_open.get(name).unwrap_or(&0),
            total: *total,
        })
        .collect();
    tag_options.sort_by(|a, b| {
        b.open_count
            .cmp(&a.open_count)
            .then(b.total.cmp(&a.total))
            .then(a.name.cmp(&b.name))
    });

    let all_tasks_for_tags = all_tasks(&conn)?;
    let mut all_tag_counts: HashMap<String, (u32, u32)> = HashMap::new();
    for t in &all_tasks_for_tags {
        for tg in &t.tags {
            let e = all_tag_counts.entry(tg.clone()).or_insert((0, 0));
            e.0 += 1;
            if !t.done {
                e.1 += 1;
            }
        }
    }
    let mut all_tags: Vec<TagOption> = all_tag_counts
        .into_iter()
        .map(|(name, (total, open_count))| TagOption {
            name,
            open_count,
            total,
        })
        .collect();
    all_tags.sort_by(|a, b| b.total.cmp(&a.total).then(a.name.cmp(&b.name)));
    all_tags.truncate(30);

    let show_open = status != "done";
    let show_done = status != "open";
    let overdue = if show_open {
        all_overdue.iter().filter(|t| matches(t)).cloned().collect()
    } else {
        vec![]
    };
    let today = if show_open {
        all_today.iter().filter(|t| matches(t)).cloned().collect()
    } else {
        vec![]
    };
    let completed_today = if show_done {
        all_done_today
            .iter()
            .filter(|t| matches(t))
            .cloned()
            .collect()
    } else {
        vec![]
    };

    let mut groups: Vec<UpcomingGroup> = Vec::new();
    if show_open {
        for t in all_upcoming.iter().filter(|t| matches(t)) {
            let d = due_date(t);
            if groups.last().map(|g| g.date.as_str()) != Some(t.due.as_str()) {
                let days = (d - base_today).num_days();
                groups.push(UpcomingGroup {
                    date: t.due.clone(),
                    label: due_label(d, base_today),
                    human: match days {
                        1 => "明天".to_string(),
                        2 => "后天".to_string(),
                        _ => format!("{days} 天后"),
                    },
                    tasks: vec![],
                });
            }
            groups.last_mut().unwrap().tasks.push(t.clone());
        }
    }

    let older_filtered: Vec<Task> = all_older.iter().filter(|t| matches(t)).cloned().collect();
    let history_matches = if status != "done" && has_filter {
        older_filtered.len() as u32
    } else {
        0
    };

    let mut older_items = Vec::new();
    let mut next_cursor = None;
    let mut older_total = older_total_all;
    if status == "done" {
        older_total = older_filtered.len() as u32;
        let hash = hash_parts(&["older", &tag, &query_lower]);
        let offset = parse_cursor(query.older_cursor.as_deref(), &hash)?;
        if offset <= older_filtered.len() {
            older_items = older_filtered
                .iter()
                .skip(offset)
                .take(OLDER_PAGE_SIZE as usize)
                .cloned()
                .collect();
            if offset + (OLDER_PAGE_SIZE as usize) < older_filtered.len() {
                next_cursor = Some(make_cursor(offset + OLDER_PAGE_SIZE as usize, &hash));
            }
        }
    }

    Ok(BoardView {
        project,
        date: base_today.format("%Y-%m-%d").to_string(),
        weekday: WEEKDAYS[base_today.weekday().num_days_from_monday() as usize].to_string(),
        date_label: format!(
            "{}年{}月{}日",
            base_today.year(),
            base_today.month(),
            base_today.day()
        ),
        day_number: format!("{:02}", base_today.day()),
        month_cn: MONTHS_CN[(base_today.month() - 1) as usize].to_string(),
        year: base_today.year().to_string(),
        stats,
        counts,
        overdue,
        today,
        completed_today,
        upcoming_groups: groups,
        older: OlderPage {
            total: older_total,
            items: older_items,
            next_cursor,
        },
        tag_options,
        history_matches,
        all_tags,
    })
}

pub fn quick_board(path: &Path, base_today: NaiveDate) -> Result<TodayBoard> {
    let conn = open_db(path)?;
    let mut board = today_board(&conn, base_today)?;
    board.project.path = path.to_string_lossy().to_string();
    Ok(board)
}

pub fn check_writable(path: &Path) -> Result<()> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(
        |e| match e {
            rusqlite::Error::SqliteFailure(f, _) if f.code == rusqlite::ErrorCode::ReadOnly => {
                TodoError::new("READ_ONLY", "数据库文件当前为只读，无法写入")
            }
            other => db_error(other),
        },
    )?;
    let _ = conn.busy_timeout(Duration::from_millis(100));
    Ok(())
}
