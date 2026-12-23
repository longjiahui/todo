use crate::date::now_iso;
use crate::db::{
    all_tasks, create_db_file, meta_value, open_db, project_ref, set_project_name, validate_db,
    validate_project_name,
};
use crate::error::{Result, TodoError};
use crate::model::ProjectRef;
use fs2::FileExt;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Registry {
    pub version: u32,
    pub active_project_id: Option<String>,
    pub projects: Vec<RegistryEntry>,
    pub open_project_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct RegistryEntry {
    pub id: String,
    pub name: String,
    pub path: String,
    pub last_opened_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRecord {
    pub id: String,
    pub name: String,
    pub path: String,
    pub exists: bool,
    pub is_open: bool,
    pub total: u32,
    pub done: u32,
    pub last_opened_at: Option<String>,
    pub last_active: bool,
    pub revision: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub tray_notice_seen: bool,
}

pub fn app_root() -> PathBuf {
    if let Ok(custom) = std::env::var("TODO_HOME") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("TodoToday")
}

pub fn projects_dir(root: &Path) -> PathBuf {
    root.join("TodoProjects")
}

pub fn registry_path(root: &Path) -> PathBuf {
    root.join("registry.json")
}

pub fn settings_path(root: &Path) -> PathBuf {
    root.join("settings.json")
}

fn desktop_lock_path(root: &Path) -> PathBuf {
    root.join("desktop.lock")
}

/// Held for the lifetime of the desktop process. The OS releases it on exit or crash.
pub fn acquire_desktop_lock(root: &Path) -> Result<fs::File> {
    ensure_root(root)?;
    let file = fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(desktop_lock_path(root))
        .map_err(|e| TodoError::new("FILE_IO", format!("无法创建桌面端锁文件：{e}")))?;
    FileExt::try_lock_exclusive(&file).map_err(|_| TodoError::new("FILE_IO", "桌面端已在运行"))?;
    Ok(file)
}

pub fn desktop_is_running(root: &Path) -> bool {
    let Ok(file) = fs::OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(desktop_lock_path(root))
    else {
        return false;
    };
    match FileExt::try_lock_exclusive(&file) {
        Ok(()) => {
            let _ = FileExt::unlock(&file);
            false
        }
        Err(_) => true,
    }
}

fn ensure_root(root: &Path) -> Result<()> {
    fs::create_dir_all(root)
        .map_err(|e| TodoError::new("FILE_IO", format!("无法创建应用数据目录：{e}")))
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| TodoError::new("FILE_IO", "应用数据路径无效"))?;
    fs::create_dir_all(parent)
        .map_err(|e| TodoError::new("FILE_IO", format!("无法创建目录：{e}")))?;
    let mut tmp = NamedTempFile::new_in(parent)
        .map_err(|e| TodoError::new("FILE_IO", format!("无法写入临时文件：{e}")))?;
    tmp.write_all(bytes)
        .map_err(|e| TodoError::new("FILE_IO", format!("写入失败：{e}")))?;
    tmp.as_file()
        .sync_all()
        .map_err(|e| TodoError::new("FILE_IO", format!("同步失败：{e}")))?;
    tmp.persist(path)
        .map_err(|e| TodoError::new("FILE_IO", format!("无法更新文件：{}", e.error)))?;
    Ok(())
}

pub fn load_registry(root: &Path) -> Result<Registry> {
    let path = registry_path(root);
    if !path.exists() {
        return Ok(Registry {
            version: 1,
            ..Default::default()
        });
    }
    let raw = fs::read_to_string(&path)
        .map_err(|e| TodoError::new("REGISTRY_CORRUPT", format!("无法读取项目登记表：{e}")))?;
    let mut reg: Registry = serde_json::from_str(&raw).map_err(|e| {
        TodoError::with_details(
            "REGISTRY_CORRUPT",
            "项目登记表已损坏，未做自动重置",
            serde_json::json!({"path": path.to_string_lossy(), "reason": e.to_string()}),
        )
    })?;
    reg.version = 1;
    Ok(reg)
}

pub fn save_registry(root: &Path, reg: &Registry) -> Result<()> {
    ensure_root(root)?;
    let raw =
        serde_json::to_vec_pretty(reg).map_err(|e| TodoError::new("FILE_IO", e.to_string()))?;
    atomic_write(&registry_path(root), &raw)
}

pub fn load_settings(root: &Path) -> Settings {
    fs::read_to_string(settings_path(root))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(root: &Path, settings: &Settings) -> Result<()> {
    ensure_root(root)?;
    let raw = serde_json::to_vec_pretty(settings)
        .map_err(|e| TodoError::new("FILE_IO", e.to_string()))?;
    atomic_write(&settings_path(root), &raw)
}

pub fn clean_path(path: &Path) -> String {
    let abs = if path.exists() {
        fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
    } else {
        std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
    };
    let s = abs.to_string_lossy().to_string();
    s.strip_prefix(r"\\?\").unwrap_or(&s).to_string()
}

pub fn same_path(a: &str, b: &str) -> bool {
    let pa = Path::new(a);
    let pb = Path::new(b);
    let ca = clean_path(pa);
    let cb = clean_path(pb);
    if cfg!(windows) {
        ca.to_lowercase() == cb.to_lowercase()
    } else {
        ca == cb
    }
}

fn lower(s: &str) -> String {
    s.trim().to_lowercase()
}

fn metadata_name(path: &str) -> Result<String> {
    let conn = open_db(Path::new(path))?;
    meta_value(&conn, "name")
}

fn registry_display_entries(reg: &Registry) -> Vec<(String, String, bool)> {
    reg.projects
        .iter()
        .map(|p| {
            let exists = Path::new(&p.path).exists();
            let name = if exists {
                metadata_name(&p.path).unwrap_or_else(|_| p.name.clone())
            } else {
                p.name.clone()
            };
            (p.id.clone(), name, exists)
        })
        .collect()
}

/// Read-only listing. Names come from the database; the registry cache is only used for missing files.
pub fn list_projects(root: &Path) -> Result<Vec<ProjectRecord>> {
    let reg = load_registry(root)?;
    let mut out = Vec::new();
    for p in &reg.projects {
        let exists = Path::new(&p.path).exists();
        let (name, revision, total, done) = if exists {
            match open_db(Path::new(&p.path)) {
                Ok(conn) => {
                    let name = meta_value(&conn, "name").unwrap_or_else(|_| p.name.clone());
                    let rev = meta_value(&conn, "revision")
                        .ok()
                        .and_then(|s| s.parse::<i64>().ok())
                        .unwrap_or(0);
                    let tasks = all_tasks(&conn).unwrap_or_default();
                    let done = tasks.iter().filter(|t| t.done).count() as u32;
                    (name, rev, tasks.len() as u32, done)
                }
                Err(_) => (p.name.clone(), 0, 0, 0),
            }
        } else {
            (p.name.clone(), 0, 0, 0)
        };
        out.push(ProjectRecord {
            id: p.id.clone(),
            name,
            path: p.path.clone(),
            exists,
            is_open: reg.open_project_ids.iter().any(|x| x == &p.id),
            total,
            done,
            last_opened_at: p.last_opened_at.clone(),
            last_active: reg.active_project_id.as_deref() == Some(p.id.as_str()),
            revision,
        });
    }
    out.sort_by(|a, b| {
        b.last_opened_at
            .clone()
            .unwrap_or_default()
            .cmp(&a.last_opened_at.clone().unwrap_or_default())
    });
    Ok(out)
}

pub fn project_ref_by_id(root: &Path, id: &str) -> Result<(Registry, ProjectRef)> {
    let reg = load_registry(root)?;
    let entry = reg
        .projects
        .iter()
        .find(|p| p.id == id)
        .ok_or_else(|| TodoError::new("PROJECT_NOT_FOUND", format!("找不到项目：{id}")))?;
    if !Path::new(&entry.path).exists() {
        return Err(TodoError::new(
            "DB_NOT_FOUND",
            format!("项目文件已丢失：{}", entry.path),
        ));
    }
    let pref = project_ref(Path::new(&entry.path))?;
    if pref.id != entry.id {
        return Err(TodoError::new("NOT_A_TODO_DB", "项目文件身份与登记不一致"));
    }
    Ok((reg, pref))
}

pub fn resolve_project_selector(root: &Path, selector: &str) -> Result<ProjectRef> {
    let reg = load_registry(root)?;
    let sel = selector.trim();
    if let Some(entry) = reg.projects.iter().find(|p| p.id == sel) {
        return project_ref_by_id(root, &entry.id).map(|(_, p)| p);
    }
    let wanted = lower(sel);
    let mut matches: Vec<ProjectRef> = Vec::new();
    for entry in &reg.projects {
        if !Path::new(&entry.path).exists() {
            continue;
        }
        let pref = project_ref(Path::new(&entry.path)).map_err(|_| {
            TodoError::new(
                "DB_CORRUPT",
                format!("项目「{}」的数据库无法读取", entry.name),
            )
        })?;
        if lower(&pref.name) == wanted {
            matches.push(pref);
        }
    }
    match matches.len() {
        0 => Err(TodoError::new(
            "PROJECT_NOT_FOUND",
            format!("找不到项目：{selector}"),
        )),
        1 => Ok(matches.remove(0)),
        _ => Err(TodoError::new(
            "PROJECT_NOT_FOUND",
            format!("项目名称不唯一：{selector}，请改用项目 ID"),
        )),
    }
}

fn unique_name(existing: &[String], desired: &str, exclude: Option<&str>) -> String {
    let base = desired.trim();
    let taken = |name: &str| {
        existing
            .iter()
            .any(|n| lower(n) == lower(name) && Some(n.as_str()) != exclude)
    };
    if !taken(base) {
        return base.to_string();
    }
    for i in 2..10000 {
        let candidate = format!("{base}（{i}）");
        if !taken(&candidate) {
            return candidate;
        }
    }
    format!("{base}-{}", uuid::Uuid::new_v4().simple())
}

/// Register an existing v2 database. Only `view` and the desktop open flow call this.
pub fn register_existing(root: &Path, path: &Path) -> Result<ProjectRef> {
    let clean = clean_path(path);
    let clean_path_buf = Path::new(&clean);
    validate_db(clean_path_buf)?;
    let mut reg = load_registry(root)?;
    let pref = project_ref(clean_path_buf)?;
    if let Some(entry) = reg.projects.iter().find(|p| p.id == pref.id) {
        if same_path(&entry.path, &clean) {
            return Ok(pref);
        }
        return Err(TodoError::new(
            "DUPLICATE_PROJECT",
            "这个项目已登记在另一位置，请使用“重新定位”",
        ));
    }
    if reg.projects.iter().any(|p| same_path(&p.path, &clean)) {
        return Err(TodoError::new(
            "DUPLICATE_PROJECT",
            "该文件已登记为另一个项目",
        ));
    }
    let names: Vec<String> = registry_display_entries(&reg)
        .into_iter()
        .map(|(_, n, _)| n)
        .collect();
    let desired = meta_value(&open_db(clean_path_buf)?, "name")?;
    let name = unique_name(&names, &desired, None);
    if name != desired {
        set_project_name(clean_path_buf, &name)?;
    }
    let pref = project_ref(clean_path_buf)?;
    let now = now_iso();
    reg.projects.push(RegistryEntry {
        id: pref.id.clone(),
        name: pref.name.clone(),
        path: clean,
        last_opened_at: Some(now),
    });
    // Registration itself must not activate the project; the window routing does that.
    save_registry(root, &reg)?;
    Ok(pref)
}

pub fn create_project(root: &Path, name: &str, path: &Path) -> Result<ProjectRef> {
    let name = validate_project_name(name)?;
    let clean = clean_path(path);
    let p = Path::new(&clean);
    if p.extension()
        .and_then(|s| s.to_str())
        .map(|s| s.eq_ignore_ascii_case("db"))
        != Some(true)
    {
        return Err(TodoError::new("INVALID_PATH", "项目文件必须以 .db 结尾"));
    }
    let mut reg = load_registry(root)?;
    let names: Vec<String> = registry_display_entries(&reg)
        .into_iter()
        .map(|(_, n, _)| n)
        .collect();
    if names.iter().any(|n| lower(n) == lower(&name)) {
        return Err(TodoError::new(
            "PROJECT_NAME_CONFLICT",
            format!("已有同名项目：{name}"),
        ));
    }
    if p.exists() {
        return Err(TodoError::new(
            "PROJECT_PATH_EXISTS",
            "该位置已有同名文件，请换一个文件名",
        ));
    }
    create_db_file(p, &name)?;
    let pref = project_ref(p)?;
    let now = now_iso();
    reg.projects.push(RegistryEntry {
        id: pref.id.clone(),
        name: pref.name.clone(),
        path: clean.clone(),
        last_opened_at: Some(now),
    });
    if let Err(e) = save_registry(root, &reg) {
        let _ = fs::remove_file(&clean);
        return Err(e);
    }
    Ok(pref)
}

pub fn rename_project(root: &Path, id: &str, name: &str) -> Result<ProjectRef> {
    let name = validate_project_name(name)?;
    let (_, pref) = project_ref_by_id(root, id)?;
    let mut reg = load_registry(root)?;
    let names: Vec<String> = registry_display_entries(&reg)
        .into_iter()
        .filter(|(pid, _, _)| pid != id)
        .map(|(_, n, _)| n)
        .collect();
    if names.iter().any(|n| lower(n) == lower(&name)) {
        return Err(TodoError::new(
            "PROJECT_NAME_CONFLICT",
            format!("已有同名项目：{name}"),
        ));
    }
    let updated = set_project_name(Path::new(&pref.path), &name)?;
    if let Some(entry) = reg.projects.iter_mut().find(|p| p.id == id) {
        entry.name = updated.name.clone();
        entry.path = pref.path.clone();
    }
    save_registry(root, &reg)?;
    Ok(updated)
}

pub fn set_open_project_ids(root: &Path, ids: &[String]) -> Result<()> {
    let mut reg = load_registry(root)?;
    if reg.open_project_ids == ids {
        return Ok(());
    }
    reg.open_project_ids = ids.to_vec();
    save_registry(root, &reg)
}

pub fn set_active_project(root: &Path, id: &str) -> Result<()> {
    let mut reg = load_registry(root)?;
    let now = now_iso();
    reg.active_project_id = Some(id.to_string());
    if let Some(entry) = reg.projects.iter_mut().find(|p| p.id == id) {
        entry.last_opened_at = Some(now);
    }
    save_registry(root, &reg)
}

pub fn unregister_project(root: &Path, id: &str) -> Result<()> {
    let mut reg = load_registry(root)?;
    if reg.open_project_ids.iter().any(|x| x == id) {
        return Err(TodoError::new(
            "PROJECT_OPEN",
            "请先关闭这个项目的窗口，再移除登记",
        ));
    }
    let before = reg.projects.len();
    reg.projects.retain(|p| p.id != id);
    if reg.projects.len() == before {
        return Err(TodoError::new("PROJECT_NOT_FOUND", "找不到这个项目"));
    }
    if reg.active_project_id.as_deref() == Some(id) {
        reg.active_project_id = reg
            .projects
            .iter()
            .filter(|p| Path::new(&p.path).exists())
            .max_by(|a, b| a.last_opened_at.cmp(&b.last_opened_at))
            .map(|p| p.id.clone());
    }
    save_registry(root, &reg)
}

pub fn relocate_project(root: &Path, id: &str, new_path: &Path) -> Result<ProjectRef> {
    let clean = clean_path(new_path);
    let cp = Path::new(&clean);
    validate_db(cp)?;
    let pref = project_ref(cp)?;
    if pref.id != id {
        return Err(TodoError::new(
            "DUPLICATE_PROJECT",
            "选择的文件不是这个项目",
        ));
    }
    let mut reg = load_registry(root)?;
    if reg
        .projects
        .iter()
        .any(|p| p.id != id && (same_path(&p.path, &clean) || p.id == pref.id))
    {
        return Err(TodoError::new(
            "DUPLICATE_PROJECT",
            "该文件已登记在另一个项目下",
        ));
    }
    let entry = reg
        .projects
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(|| TodoError::new("PROJECT_NOT_FOUND", "找不到这个项目"))?;
    entry.path = clean;
    entry.name = pref.name.clone();
    save_registry(root, &reg)?;
    Ok(pref)
}

/// The caller must have closed all window bindings for this project first.
pub fn trash_project(root: &Path, id: &str) -> Result<()> {
    let mut reg = load_registry(root)?;
    let entry = reg
        .projects
        .iter()
        .find(|p| p.id == id)
        .cloned()
        .ok_or_else(|| TodoError::new("PROJECT_NOT_FOUND", "找不到这个项目"))?;
    if Path::new(&entry.path).exists() {
        trash::delete(&entry.path)
            .map_err(|e| TodoError::new("TRASH_FAILED", format!("移入回收站失败：{e}")))?;
    }
    reg.projects.retain(|p| p.id != id);
    reg.open_project_ids.retain(|x| x != id);
    if reg.active_project_id.as_deref() == Some(id) {
        reg.active_project_id = reg
            .projects
            .iter()
            .filter(|p| Path::new(&p.path).exists())
            .max_by(|a, b| a.last_opened_at.cmp(&b.last_opened_at))
            .map(|p| p.id.clone());
    }
    save_registry(root, &reg)
}

pub fn project_exists(root: &Path, id: &str) -> bool {
    load_registry(root)
        .ok()
        .map(|r| {
            r.projects
                .iter()
                .any(|p| p.id == id && Path::new(&p.path).exists())
        })
        .unwrap_or(false)
}
