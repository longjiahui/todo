use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    WindowEvent,
};
use todo_core::*;

#[derive(Default)]
struct Inner {
    /// window label -> bound project id (None = the single empty-state window)
    bindings: HashMap<String, Option<String>>,
    focus_order: Vec<String>,
    dirty: HashSet<String>,
    watch: HashMap<String, (i64, String, bool)>,
    tray_sig: String,
    /// Project of the most recently closed window; None when it was the empty-state window.
    last_closed_project: Option<String>,
}

pub struct AppState {
    inner: Mutex<Inner>,
    root: PathBuf,
    _desktop_lock: Option<std::fs::File>,
}

impl AppState {
    fn new() -> Self {
        let root = app_root();
        let lock = match acquire_desktop_lock(&root) {
            Ok(f) => Some(f),
            Err(e) => {
                log_err("acquire desktop lock", e);
                None
            }
        };
        Self {
            inner: Mutex::new(Inner::default()),
            root,
            _desktop_lock: lock,
        }
    }
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectContext {
    pub id: String,
    pub name: String,
    pub path: String,
    pub exists: bool,
    pub revision: i64,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WindowContext {
    pub label: String,
    pub project_id: Option<String>,
    pub project: Option<ProjectContext>,
    pub projects: Vec<ProjectRecord>,
    pub default_projects_dir: String,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RouteResult {
    pub outcome: String,
    pub label: String,
    pub project_id: String,
}

fn log_err(what: &str, err: impl std::fmt::Display) {
    eprintln!("[todo-desktop] {what}: {err}");
}

fn arg_project_id(args: &[String]) -> Option<String> {
    args.iter()
        .position(|a| a == "--open-project-id")
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn window_title_for(name: &str) -> String {
    format!("{name} — 今日待办")
}

fn active_project_id(inner: &Inner) -> Option<String> {
    inner
        .focus_order
        .iter()
        .rev()
        .find(|l| inner.bindings.contains_key(*l))
        .and_then(|l| inner.bindings.get(l).cloned().flatten())
}

fn active_label(inner: &Inner) -> Option<String> {
    inner
        .focus_order
        .iter()
        .rev()
        .find(|l| inner.bindings.contains_key(*l))
        .cloned()
}

fn label_for_project(inner: &Inner, project_id: &str) -> Option<String> {
    inner
        .bindings
        .iter()
        .find(|(_, v)| v.as_deref() == Some(project_id))
        .map(|(k, _)| k.clone())
}

fn empty_label(inner: &Inner) -> Option<String> {
    inner
        .bindings
        .iter()
        .find(|(_, v)| v.is_none())
        .map(|(k, _)| k.clone())
}

fn open_ids(inner: &Inner) -> Vec<String> {
    let mut ids: Vec<String> = inner.bindings.values().filter_map(|v| v.clone()).collect();
    ids.sort();
    ids.dedup();
    ids
}

fn mark_focused(inner: &mut Inner, label: &str) {
    if !inner.bindings.contains_key(label) {
        return;
    }
    inner.focus_order.retain(|l| l != label);
    inner.focus_order.push(label.to_string());
}

fn focus_existing(app: &AppHandle, label: &str) {
    if let Some(win) = app.get_webview_window(label) {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn broadcast_context(app: &AppHandle, except: Option<&str>) {
    let labels: Vec<String> = {
        let state = app.state::<AppState>();
        let inner = state.inner.lock().unwrap();
        inner.bindings.keys().cloned().collect()
    };
    for label in labels {
        if Some(label.as_str()) == except {
            continue;
        }
        let _ = app.emit_to(label.as_str(), "context-changed", ());
    }
}

// ---------------------------------------------------------------------------
// Tray
// ---------------------------------------------------------------------------

fn recent_suffix(active: Option<&str>, p: &ProjectRecord) -> &'static str {
    if active == Some(p.id.as_str()) {
        "  ✓"
    } else if p.is_open {
        "  · 已打开"
    } else if !p.exists {
        "  · 文件丢失"
    } else {
        ""
    }
}

fn refresh_tray(app: &AppHandle) {
    let state = app.state::<AppState>();
    let root = state.root.clone();
    let (active_pid, has_windows) = {
        let inner = state.inner.lock().unwrap();
        (active_project_id(&inner), !inner.bindings.is_empty())
    };
    let projects = match list_projects(&root) {
        Ok(p) => p,
        Err(e) => {
            log_err("list projects for tray", e);
            return;
        }
    };
    let active = active_pid
        .as_deref()
        .and_then(|id| projects.iter().find(|p| p.id == id));
    let (line1, line2, quick_enabled, quick_text) = match active {
        Some(p) => {
            let name = if p.exists {
                p.name.clone()
            } else {
                format!("{}（文件丢失）", p.name)
            };
            let line1 = format!("今日待办 · {name}");
            let line2 = if !p.exists {
                "今天：—".to_string()
            } else {
                match quick_board(&PathBuf::from(&p.path), today_local()) {
                    Ok(b) => {
                        let s = &b.stats;
                        if s.total == 0 {
                            "今天：没有待办".to_string()
                        } else if s.remaining == 0 && s.done_today > 0 {
                            format!("今天：全部完成 · 已完成 {}", s.done_today)
                        } else {
                            format!(
                                "今天：未完成 {}（今日到期 {} · 逾期 {}）· 已完成 {}",
                                s.remaining, s.due_today, s.overdue, s.done_today
                            )
                        }
                    }
                    Err(_) => "今天：—".to_string(),
                }
            };
            (line1, line2, p.exists, format!("快速添加…（{}）", p.name))
        }
        None => (
            "今日待办".to_string(),
            if has_windows {
                "尚未选择项目 · 单击托盘图标选择项目".to_string()
            } else {
                "没有打开的项目 · 单击托盘图标打开项目列表".to_string()
            },
            false,
            "快速添加…".to_string(),
        ),
    };
    let recent: Vec<ProjectRecord> = projects.into_iter().take(5).collect();
    let sig = serde_json::json!([
        line1,
        line2,
        quick_enabled,
        quick_text,
        recent
            .iter()
            .map(|p| (
                p.id.clone(),
                p.name.clone(),
                p.exists,
                p.is_open,
                recent_suffix(active_pid.as_deref(), p)
            ))
            .collect::<Vec<_>>()
    ])
    .to_string();
    {
        let mut inner = state.inner.lock().unwrap();
        if inner.tray_sig == sig {
            return;
        }
        inner.tray_sig = sig;
    }
    let Some(tray) = app.tray_by_id("main-tray") else {
        return;
    };

    let header1 = match MenuItem::with_id(app, "tray_header1", &line1, false, None::<&str>) {
        Ok(i) => i,
        Err(e) => {
            log_err("tray header", e);
            return;
        }
    };
    let header2 = match MenuItem::with_id(app, "tray_header2", &line2, false, None::<&str>) {
        Ok(i) => i,
        Err(e) => {
            log_err("tray header", e);
            return;
        }
    };
    let sep1 = match PredefinedMenuItem::separator(app) {
        Ok(i) => i,
        Err(_) => return,
    };
    let quick = match MenuItem::with_id(
        app,
        "tray_quick_add",
        &quick_text,
        quick_enabled,
        None::<&str>,
    ) {
        Ok(i) => i,
        Err(_) => return,
    };
    let recent_menu = match Submenu::with_id(app, "tray_recent", "最近项目", true) {
        Ok(s) => s,
        Err(_) => return,
    };
    if recent.is_empty() {
        if let Ok(item) =
            MenuItem::with_id(app, "tray_recent_empty", "暂无项目", false, None::<&str>)
        {
            let _ = recent_menu.append(&item);
        }
    } else {
        for p in &recent {
            let text = format!("{}{}", p.name, recent_suffix(active_pid.as_deref(), p));
            let enabled = p.exists || p.is_open;
            let id = format!("recent:{}", p.id);
            if let Ok(item) = MenuItem::with_id(app, id, text, enabled, None::<&str>) {
                let _ = recent_menu.append(&item);
            }
        }
    }
    let sep2 = match PredefinedMenuItem::separator(app) {
        Ok(i) => i,
        Err(_) => return,
    };
    let quit = match MenuItem::with_id(app, "tray_quit", "退出今日待办", true, None::<&str>) {
        Ok(i) => i,
        Err(_) => return,
    };
    let menu = match Menu::with_items(
        app,
        &[
            &header1,
            &header2,
            &sep1,
            &quick,
            &recent_menu,
            &sep2,
            &quit,
        ],
    ) {
        Ok(m) => m,
        Err(e) => {
            log_err("tray menu", e);
            return;
        }
    };
    let _ = tray.set_menu(Some(menu));
    let tooltip = format!("{line1}\n{line2}");
    let _ = tray.set_tooltip(Some(&tooltip));
}

fn show_recent_window(app: &AppHandle) {
    let (label, last_closed) = {
        let state = app.state::<AppState>();
        let inner = state.inner.lock().unwrap();
        (active_label(&inner), inner.last_closed_project.clone())
    };
    if let Some(l) = label {
        focus_existing(app, &l);
        return;
    }
    if let Some(pid) = last_closed {
        if let Err(e) = open_project_in_own_window(app, &pid) {
            log_err("open last closed project from tray", e);
            if let Err(e2) = ensure_empty_window(app) {
                log_err("open empty window", e2);
            }
        }
        return;
    }
    if let Err(e) = ensure_empty_window(app) {
        log_err("open empty window", e);
    }
}

fn clear_open_state(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Err(e) = set_open_project_ids(&state.root, &[]) {
        log_err("clear open projects", e);
    }
}

fn begin_quit(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (dirty_label, dirty_count, active) = {
        let inner = state.inner.lock().unwrap();
        let dirty: Vec<&String> = inner
            .dirty
            .iter()
            .filter(|l| inner.bindings.contains_key(*l))
            .collect();
        let label = inner
            .focus_order
            .iter()
            .rev()
            .find(|l| dirty.iter().any(|d| d.as_str() == l.as_str()))
            .cloned();
        (label, dirty.len(), active_label(&inner))
    };
    if let Some(label) = dirty_label {
        focus_existing(app, &label);
        let _ = app.emit_to(
            label.as_str(),
            "quit-requested",
            serde_json::json!({ "dirtyCount": dirty_count }),
        );
    } else {
        let _ = active;
        clear_open_state(app);
        app.exit(0);
    }
}

fn init_tray(app: &AppHandle) -> tauri::Result<()> {
    let icon = app.default_window_icon().cloned();
    let mut builder = TrayIconBuilder::with_id("main-tray")
        .tooltip("今日待办")
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref().to_string();
            match id.as_str() {
                "tray_quick_add" => {
                    let state = app.state::<AppState>();
                    let (label, ok) = {
                        let inner = state.inner.lock().unwrap();
                        let label = inner.focus_order.iter().rev().find_map(|l| {
                            let pid = inner.bindings.get(l)?.as_deref()?;
                            Some((l.clone(), pid.to_string()))
                        });
                        match label {
                            Some((l, pid)) => {
                                let exists = project_ref_by_id(&state.root, &pid).is_ok();
                                (Some(l), exists)
                            }
                            None => (None, false),
                        }
                    };
                    if ok {
                        if let Some(l) = label {
                            focus_existing(app, &l);
                            let _ = app.emit_to(l.as_str(), "quick-add", ());
                        }
                    }
                }
                "tray_quit" => begin_quit(app),
                other => {
                    if let Some(pid) = other.strip_prefix("recent:") {
                        if let Err(e) = open_project_in_own_window(app, pid) {
                            log_err("open recent from tray", e);
                            show_recent_window(app);
                        }
                    }
                }
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_recent_window(tray.app_handle());
            }
        });
    if let Some(icon) = icon {
        builder = builder.icon(icon);
    }
    builder.build(app)?;
    refresh_tray(app);
    Ok(())
}

// ---------------------------------------------------------------------------
// Window creation and binding
// ---------------------------------------------------------------------------

fn remember_bind(app: &AppHandle, label: &str, pid: Option<String>) {
    let state = app.state::<AppState>();
    let mut inner = state.inner.lock().unwrap();
    inner.bindings.insert(label.to_string(), pid);
    inner.focus_order.retain(|l| l != label);
    inner.focus_order.push(label.to_string());
}

fn rollback_bind(app: &AppHandle, label: &str) {
    let state = app.state::<AppState>();
    let mut inner = state.inner.lock().unwrap();
    inner.bindings.remove(label);
    inner.focus_order.retain(|l| l != label);
    inner.watch.remove(label);
}

fn activate_label(app: &AppHandle, label: &str) {
    let state = app.state::<AppState>();
    let (open, active_pid) = {
        let mut inner = state.inner.lock().unwrap();
        mark_focused(&mut inner, label);
        (open_ids(&inner), active_project_id(&inner))
    };
    if let Err(e) = set_open_project_ids(&state.root, &open) {
        log_err("sync open projects", e);
    }
    if let Some(pid) = active_pid {
        if let Err(e) = set_active_project(&state.root, &pid) {
            log_err("set active project", e);
        }
    }
    refresh_tray(app);
}

fn build_window(
    app: &AppHandle,
    label: &str,
    title: &str,
    size: (f64, f64),
) -> Result<WebviewWindow, String> {
    WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
        .title(title)
        .inner_size(size.0, size.1)
        .min_inner_size(900.0, 600.0)
        .decorations(false)
        .build()
        .map_err(|e| e.to_string())
}

fn ensure_empty_window(app: &AppHandle) -> Result<String, TodoError> {
    let existing = {
        let state = app.state::<AppState>();
        let inner = state.inner.lock().unwrap();
        if !inner.bindings.is_empty() {
            active_label(&inner).or_else(|| inner.bindings.keys().next().cloned())
        } else {
            None
        }
    };
    if let Some(l) = existing {
        focus_existing(app, &l);
        return Ok(l);
    }
    let label = "empty".to_string();
    remember_bind(app, &label, None);
    if let Err(e) = build_window(app, &label, "今日待办", (1120.0, 760.0)) {
        rollback_bind(app, &label);
        return Err(TodoError::new("VIEW_FAILED", format!("无法创建窗口：{e}")));
    }
    activate_label(app, &label);
    if let Some(w) = app.get_webview_window(&label) {
        let _ = w.set_focus();
    }
    Ok(label)
}

fn open_project_in_own_window(app: &AppHandle, project_id: &str) -> Result<RouteResult, TodoError> {
    let state = app.state::<AppState>();
    let root = state.root.clone();
    let (reg, pref) = project_ref_by_id(&root, project_id)?;
    let entry = reg
        .projects
        .iter()
        .find(|p| p.id == project_id)
        .cloned()
        .ok_or_else(|| TodoError::new("PROJECT_NOT_FOUND", "找不到项目"))?;
    let _ = pref;
    let (existing, empty) = {
        let inner = state.inner.lock().unwrap();
        (label_for_project(&inner, project_id), empty_label(&inner))
    };
    if let Some(label) = existing {
        let _ = app.emit_to(label.as_str(), "context-changed", ());
        focus_existing(app, &label);
        activate_label(app, &label);
        return Ok(RouteResult {
            outcome: "focused".into(),
            label,
            project_id: project_id.to_string(),
        });
    }
    if let Some(label) = empty {
        let title = window_title_for(&entry.name);
        remember_bind(app, &label, Some(project_id.to_string()));
        if let Some(w) = app.get_webview_window(&label) {
            let _ = w.set_title(&title);
        }
        activate_label(app, &label);
        let _ = app.emit_to(label.as_str(), "context-changed", ());
        broadcast_context(app, Some(&label));
        focus_existing(app, &label);
        return Ok(RouteResult {
            outcome: "opened".into(),
            label,
            project_id: project_id.to_string(),
        });
    }
    let label = format!(
        "project-{}",
        &uuid::Uuid::new_v4().simple().to_string()[..8]
    );
    let title = window_title_for(&entry.name);
    remember_bind(app, &label, Some(project_id.to_string()));
    if let Err(e) = build_window(app, &label, &title, (1280.0, 860.0)) {
        rollback_bind(app, &label);
        return Err(TodoError::new("VIEW_FAILED", format!("无法创建窗口：{e}")));
    }
    activate_label(app, &label);
    broadcast_context(app, Some(&label));
    if let Some(w) = app.get_webview_window(&label) {
        let _ = w.set_focus();
    }
    Ok(RouteResult {
        outcome: "opened".into(),
        label,
        project_id: project_id.to_string(),
    })
}

/// Remove a window binding, refresh registry/tray, then destroy the window.
fn retire_window(app: &AppHandle, label: &str) {
    let state = app.state::<AppState>();
    let (open, fallback_pid) = {
        let mut inner = state.inner.lock().unwrap();
        let closed_pid = inner.bindings.remove(label).flatten();
        inner.focus_order.retain(|l| l != label);
        inner.dirty.remove(label);
        inner.watch.remove(label);
        inner.last_closed_project = closed_pid;
        (open_ids(&inner), active_project_id(&inner))
    };
    if let Err(e) = set_open_project_ids(&state.root, &open) {
        log_err("sync open projects", e);
    }
    if let Some(pid) = fallback_pid {
        if let Err(e) = set_active_project(&state.root, &pid) {
            log_err("set fallback active project", e);
        }
    }
    refresh_tray(app);
    broadcast_context(app, Some(label));
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.destroy();
    }
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

#[tauri::command]
async fn get_context(
    state: State<'_, AppState>,
    window: WebviewWindow,
) -> Result<WindowContext, TodoError> {
    let label = window.label().to_string();
    let (pid, open_set) = {
        let inner = state.inner.lock().unwrap();
        let pid = inner.bindings.get(&label).cloned().flatten();
        let set: HashSet<String> = inner.bindings.values().filter_map(|v| v.clone()).collect();
        (pid, set)
    };
    let mut projects = list_projects(&state.root)?;
    for p in &mut projects {
        p.is_open = open_set.contains(&p.id);
    }
    let project = pid.as_ref().and_then(|id| {
        projects
            .iter()
            .find(|p| &p.id == id)
            .map(|p| ProjectContext {
                id: p.id.clone(),
                name: p.name.clone(),
                path: p.path.clone(),
                exists: p.exists,
                revision: p.revision,
            })
    });
    let project_id = project.as_ref().map(|p| p.id.clone()).or(pid);
    Ok(WindowContext {
        label,
        project_id,
        project,
        projects,
        default_projects_dir: projects_dir(&state.root).to_string_lossy().to_string(),
    })
}

#[tauri::command]
async fn switch_project(
    app: AppHandle,
    state: State<'_, AppState>,
    window: WebviewWindow,
    project_id: String,
) -> Result<RouteResult, TodoError> {
    let label = window.label().to_string();
    let (existing_other, current) = {
        let inner = state.inner.lock().unwrap();
        let other = label_for_project(&inner, &project_id).filter(|l| l != &label);
        (other, inner.bindings.get(&label).cloned().flatten())
    };
    if let Some(other) = existing_other {
        focus_existing(&app, &other);
        activate_label(&app, &other);
        return Ok(RouteResult {
            outcome: "focused".into(),
            label: other,
            project_id,
        });
    }
    if current.as_deref() == Some(project_id.as_str()) {
        return Ok(RouteResult {
            outcome: "switched".into(),
            label,
            project_id,
        });
    }
    let (_, pref) = project_ref_by_id(&state.root, &project_id)?;
    remember_bind(&app, &label, Some(project_id.clone()));
    if let Some(w) = app.get_webview_window(&label) {
        let _ = w.set_title(&format!("{} — 今日待办", pref.name));
    }
    activate_label(&app, &label);
    broadcast_context(&app, Some(&label));
    Ok(RouteResult {
        outcome: "switched".into(),
        label,
        project_id,
    })
}

#[tauri::command]
async fn open_project_in_window(
    app: AppHandle,
    project_id: String,
) -> Result<RouteResult, TodoError> {
    open_project_in_own_window(&app, &project_id)
}

#[tauri::command]
async fn create_and_open_project(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
    path: String,
) -> Result<RouteResult, TodoError> {
    let pref = create_project(&state.root, &name, &PathBuf::from(path))?;
    open_project_in_own_window(&app, &pref.id)
}

#[tauri::command]
async fn open_project_path(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<RouteResult, TodoError> {
    let pref = register_existing(&state.root, &PathBuf::from(path))?;
    open_project_in_own_window(&app, &pref.id)
}

#[tauri::command]
async fn rename_project_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    name: String,
) -> Result<ProjectRef, TodoError> {
    let updated = rename_project(&state.root, &project_id, &name)?;
    let labels: Vec<(String, Option<String>)> = {
        let inner = state.inner.lock().unwrap();
        inner
            .bindings
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    };
    for (label, pid) in &labels {
        if pid.as_deref() == Some(project_id.as_str()) {
            if let Some(w) = app.get_webview_window(label) {
                let _ = w.set_title(&format!("{} — 今日待办", updated.name));
            }
        }
    }
    refresh_tray(&app);
    broadcast_context(&app, None);
    Ok(updated)
}

#[tauri::command]
async fn unregister_project_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
) -> Result<(), TodoError> {
    unregister_project(&state.root, &project_id)?;
    refresh_tray(&app);
    broadcast_context(&app, None);
    Ok(())
}

#[tauri::command]
async fn relocate_project_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    project_id: String,
    path: String,
) -> Result<ProjectRef, TodoError> {
    let pref = relocate_project(&state.root, &project_id, &PathBuf::from(path))?;
    refresh_tray(&app);
    broadcast_context(&app, None);
    Ok(pref)
}

#[tauri::command]
async fn trash_project_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    window: WebviewWindow,
    project_id: String,
    confirm_name: String,
) -> Result<(), TodoError> {
    let label = window.label().to_string();
    let (bound_label, name) = {
        let inner = state.inner.lock().unwrap();
        let bound = label_for_project(&inner, &project_id);
        let name = list_projects(&state.root)?
            .into_iter()
            .find(|p| p.id == project_id)
            .map(|p| p.name)
            .unwrap_or_default();
        (bound, name)
    };
    if confirm_name.trim() != name {
        return Err(TodoError::new(
            "INVALID_ARGUMENT",
            "请输入完整的项目名称以确认删除",
        ));
    }
    if let Some(other) = bound_label.as_deref() {
        if other != label.as_str() {
            return Err(TodoError::new(
                "PROJECT_OPEN_OTHER",
                "这个项目正在另一个窗口中打开，请先关闭那个窗口",
            ));
        }
    }
    trash_project(&state.root, &project_id)?;
    if bound_label.as_deref() == Some(label.as_str()) {
        // Let the IPC response reach the page before the window is destroyed.
        let app2 = app.clone();
        let lbl = label.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(180));
            retire_window(&app2, &lbl);
        });
    } else {
        refresh_tray(&app);
        broadcast_context(&app, Some(&label));
    }
    Ok(())
}

#[tauri::command]
async fn get_board(
    state: State<'_, AppState>,
    project_id: String,
    query: BoardQuery,
) -> Result<BoardView, TodoError> {
    let (_, pref) = project_ref_by_id(&state.root, &project_id)?;
    query_board(&PathBuf::from(pref.path), &query, today_local())
}

#[tauri::command]
async fn create_task_cmd(
    state: State<'_, AppState>,
    project_id: String,
    input: NewTask,
) -> Result<Task, TodoError> {
    let (_, pref) = project_ref_by_id(&state.root, &project_id)?;
    let mut conn = open_db(&PathBuf::from(pref.path))?;
    create_task(&mut conn, input, today_local())
}

#[tauri::command]
async fn update_task_cmd(
    state: State<'_, AppState>,
    project_id: String,
    id: i64,
    patch: TaskPatch,
) -> Result<Task, TodoError> {
    let (_, pref) = project_ref_by_id(&state.root, &project_id)?;
    let mut conn = open_db(&PathBuf::from(pref.path))?;
    update_task(&mut conn, id, patch, today_local())
}

#[tauri::command]
async fn set_task_done(
    state: State<'_, AppState>,
    project_id: String,
    id: i64,
    done: bool,
) -> Result<Task, TodoError> {
    let (_, pref) = project_ref_by_id(&state.root, &project_id)?;
    let mut conn = open_db(&PathBuf::from(pref.path))?;
    set_done(&mut conn, id, done)
}

#[tauri::command]
async fn reschedule_task_cmd(
    state: State<'_, AppState>,
    project_id: String,
    id: i64,
    due: String,
) -> Result<Task, TodoError> {
    let (_, pref) = project_ref_by_id(&state.root, &project_id)?;
    let mut conn = open_db(&PathBuf::from(pref.path))?;
    reschedule_task(&mut conn, id, &due, today_local())
}

#[tauri::command]
async fn delete_task_cmd(
    state: State<'_, AppState>,
    project_id: String,
    id: i64,
) -> Result<Task, TodoError> {
    let (_, pref) = project_ref_by_id(&state.root, &project_id)?;
    let mut conn = open_db(&PathBuf::from(pref.path))?;
    delete_task(&mut conn, id)
}

#[tauri::command]
async fn set_window_dirty(
    state: State<'_, AppState>,
    window: WebviewWindow,
    dirty: bool,
) -> Result<(), TodoError> {
    let mut inner = state.inner.lock().unwrap();
    if dirty {
        inner.dirty.insert(window.label().to_string());
    } else {
        inner.dirty.remove(window.label());
    }
    Ok(())
}

#[tauri::command]
async fn finalize_close(app: AppHandle, window: WebviewWindow) {
    retire_window(&app, window.label());
}

#[tauri::command]
async fn perform_quit(app: AppHandle) {
    clear_open_state(&app);
    app.exit(0);
}

// ---------------------------------------------------------------------------
// Focus, watcher, startup
// ---------------------------------------------------------------------------

fn handle_focus(app: &AppHandle, label: &str) {
    let state = app.state::<AppState>();
    let (open, active_pid, ok) = {
        let mut inner = state.inner.lock().unwrap();
        if !inner.bindings.contains_key(label) {
            return;
        }
        mark_focused(&mut inner, label);
        (open_ids(&inner), active_project_id(&inner), true)
    };
    if ok {
        let _ = set_open_project_ids(&state.root, &open);
        if let Some(pid) = active_pid {
            let _ = set_active_project(&state.root, &pid);
        }
        refresh_tray(app);
    }
}

fn spawn_watcher(app: AppHandle) {
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(1200));
        let state = app.state::<AppState>();
        let root = state.root.clone();
        let today = today_local().format("%Y-%m-%d").to_string();
        let bindings: Vec<(String, String)> = {
            let inner = state.inner.lock().unwrap();
            inner
                .bindings
                .iter()
                .filter_map(|(k, v)| v.clone().map(|p| (k.clone(), p)))
                .collect()
        };
        let registry = load_registry(&root).ok();
        let mut changed: Vec<(String, String)> = Vec::new();
        for (label, pid) in bindings {
            let Some(entry) = registry
                .as_ref()
                .and_then(|r| r.projects.iter().find(|p| p.id == pid))
            else {
                continue;
            };
            let path = PathBuf::from(&entry.path);
            let exists = path.exists();
            let rev = if exists {
                project_revision(&path).unwrap_or(-1)
            } else {
                0
            };
            let now = (rev, today.clone(), exists);
            let prev = {
                let mut inner = state.inner.lock().unwrap();
                inner.watch.insert(label.clone(), now.clone())
            };
            if prev.as_ref() != Some(&now) {
                changed.push((label, pid));
            }
        }
        for (label, pid) in changed {
            let _ = app.emit_to(
                label.as_str(),
                "data-changed",
                serde_json::json!({ "projectId": pid, "date": today }),
            );
        }
        refresh_tray(&app);
    });
}

fn handle_launch_args(app: &AppHandle, args: &[String]) {
    if let Some(pid) = arg_project_id(args) {
        if let Err(e) = open_project_in_own_window(app, &pid) {
            log_err("open project from args", e);
            if let Err(e2) = ensure_empty_window(app) {
                log_err("ensure empty", e2);
            }
        }
    } else {
        show_recent_window(app);
    }
}

pub fn run() {
    let app = tauri::Builder::default()
        .manage(AppState::new())
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            handle_launch_args(app, &args);
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle().clone();
            if let Err(e) = init_tray(&handle) {
                log_err("init tray", e);
            }
            let state = app.state::<AppState>();
            let args: Vec<String> = std::env::args().skip(1).collect();
            if let Some(pid) = arg_project_id(&args) {
                if let Err(e) = open_project_in_own_window(&handle, &pid) {
                    log_err("open initial project", e);
                    let _ = ensure_empty_window(&handle);
                }
            } else {
                let reg = load_registry(&state.root).unwrap_or_default();
                let active = reg.active_project_id.as_deref().and_then(|id| {
                    reg.projects
                        .iter()
                        .find(|p| p.id == id && PathBuf::from(&p.path).exists())
                        .map(|p| p.id.clone())
                });
                match active {
                    Some(pid) => {
                        if let Err(e) = open_project_in_own_window(&handle, &pid) {
                            log_err("restore active project", e);
                            let _ = ensure_empty_window(&handle);
                        }
                    }
                    None => {
                        let _ = ensure_empty_window(&handle);
                    }
                }
            }
            spawn_watcher(handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            let app = window.app_handle();
            match event {
                WindowEvent::Focused(true) => handle_focus(app, window.label()),
                WindowEvent::CloseRequested { api, .. } => {
                    api.prevent_close();
                    let _ = window.emit("close-requested", ());
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_context,
            switch_project,
            open_project_in_window,
            create_and_open_project,
            open_project_path,
            rename_project_cmd,
            unregister_project_cmd,
            relocate_project_cmd,
            trash_project_cmd,
            get_board,
            create_task_cmd,
            update_task_cmd,
            set_task_done,
            reschedule_task_cmd,
            delete_task_cmd,
            set_window_dirty,
            finalize_close,
            perform_quit,
        ])
        .build(tauri::generate_context!())
        .expect("error while running TodoToday");
    app.run(|_app_handle, event| {
        if let tauri::RunEvent::ExitRequested {
            api, code: None, ..
        } = event
        {
            // Closing the last window destroys it but the app stays in the tray.
            // Only the tray quit action (app.exit) may terminate the process.
            api.prevent_exit();
        }
    });
}
