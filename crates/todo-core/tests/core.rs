use chrono::NaiveDate;
use std::path::PathBuf;
use tempfile::TempDir;
use todo_core::*;

fn temp() -> TempDir {
    tempfile::tempdir().unwrap()
}

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn db_path(dir: &TempDir) -> PathBuf {
    dir.path().join("sample.db")
}

#[test]
fn create_and_query_board() {
    let dir = temp();
    let path = db_path(&dir);
    create_db_file(&path, "我的待办").unwrap();
    let mut conn = open_db(&path).unwrap();
    let base = today_local();
    let yesterday = (base - chrono::Duration::days(1))
        .format("%Y-%m-%d")
        .to_string();
    let a = create_task(
        &mut conn,
        NewTask {
            title: "逾期的".into(),
            due: Some(yesterday),
            priority: Some(1),
            tags: vec!["工作".into()],
            ..Default::default()
        },
        base,
    )
    .unwrap();
    create_task(
        &mut conn,
        NewTask {
            title: "今天".into(),
            due: None,
            priority: Some(2),
            ..Default::default()
        },
        base,
    )
    .unwrap();
    let c = create_task(
        &mut conn,
        NewTask {
            title: "未来".into(),
            due: Some("tomorrow".into()),
            ..Default::default()
        },
        base,
    )
    .unwrap();
    set_done(&mut conn, a.id, true).unwrap();
    let board = query_board(
        &path,
        &BoardQuery {
            status: Some("all".into()),
            ..Default::default()
        },
        base,
    )
    .unwrap();
    assert_eq!(board.project.name, "我的待办");
    assert_eq!(board.stats.done_today, 1);
    assert_eq!(board.stats.due_today, 1);
    assert_eq!(board.stats.overdue, 0);
    assert_eq!(board.counts.done, 1);
    assert_eq!(board.upcoming_groups.len(), 1);
    assert_eq!(board.upcoming_groups[0].tasks[0].id, c.id);
    assert_eq!(board.today[0].title, "今天");
}

#[test]
fn validation_and_idempotence() {
    let dir = temp();
    let path = db_path(&dir);
    create_db_file(&path, "P").unwrap();
    let mut conn = open_db(&path).unwrap();
    let base = day(2026, 12, 23);
    assert_eq!(
        create_task(
            &mut conn,
            NewTask {
                title: "  ".into(),
                ..Default::default()
            },
            base
        )
        .unwrap_err()
        .code,
        "TITLE_EMPTY"
    );
    assert_eq!(
        create_task(
            &mut conn,
            NewTask {
                title: "x".into(),
                due: Some("2026-02-30".into()),
                ..Default::default()
            },
            base
        )
        .unwrap_err()
        .code,
        "INVALID_DATE"
    );
    let t = create_task(
        &mut conn,
        NewTask {
            title: " 写周报 ".into(),
            priority: Some(1),
            tags: vec!["#工作".into(), "工作".into()],
            ..Default::default()
        },
        base,
    )
    .unwrap();
    assert_eq!(t.title, "写周报");
    assert_eq!(t.tags, vec!["工作"]);
    let t2 = set_done(&mut conn, t.id, true).unwrap();
    assert!(t2.done);
    let t3 = set_done(&mut conn, t.id, true).unwrap();
    assert_eq!(t2.updated_at, t3.updated_at);
    assert_eq!(
        reschedule_task(&mut conn, t.id, "tomorrow", base)
            .unwrap_err()
            .code,
        "TASK_DONE"
    );
    let undone = set_done(&mut conn, t.id, false).unwrap();
    assert!(undone.completed_at.is_none());
}

#[test]
fn list_filters_and_cursor_are_bound() {
    let dir = temp();
    let path = db_path(&dir);
    create_db_file(&path, "P").unwrap();
    let mut conn = open_db(&path).unwrap();
    let base = day(2026, 12, 23);
    for i in 0..5 {
        let t = create_task(
            &mut conn,
            NewTask {
                title: format!("任务 {i}"),
                due: Some("2026-12-24".into()),
                priority: Some(2),
                tags: vec!["工作".into()],
                ..Default::default()
            },
            base,
        )
        .unwrap();
        if i < 3 {
            set_done(&mut conn, t.id, true).unwrap();
        }
    }
    let p1 = list_tasks(
        &conn,
        &ListFilter {
            state: Some("done".into()),
            limit: Some(2),
            ..Default::default()
        },
        base,
    )
    .unwrap();
    assert_eq!(p1.items.len(), 2);
    assert!(p1.next_cursor.is_some());
    let p2 = list_tasks(
        &conn,
        &ListFilter {
            state: Some("done".into()),
            limit: Some(2),
            cursor: p1.next_cursor.clone(),
            ..Default::default()
        },
        base,
    )
    .unwrap();
    assert_eq!(p2.items.len(), 1);
    let bad = list_tasks(
        &conn,
        &ListFilter {
            state: Some("done".into()),
            query: Some("任务".into()),
            limit: Some(2),
            cursor: p1.next_cursor.clone(),
            ..Default::default()
        },
        base,
    )
    .unwrap_err();
    assert_eq!(bad.code, "INVALID_CURSOR");
    let open = list_tasks(
        &conn,
        &ListFilter {
            state: Some("open".into()),
            done_from: Some("2026-12-01".into()),
            ..Default::default()
        },
        base,
    )
    .unwrap_err();
    assert_eq!(open.code, "INVALID_ARGUMENT");
}

#[test]
fn history_is_paginated_and_searchable() {
    let dir = temp();
    let path = db_path(&dir);
    create_db_file(&path, "P").unwrap();
    let mut conn = open_db(&path).unwrap();
    let base = day(2026, 12, 30);
    for i in 0..35 {
        let t = create_task(
            &mut conn,
            NewTask {
                title: format!("历史 {i}"),
                tags: vec!["复盘".into()],
                ..Default::default()
            },
            base,
        )
        .unwrap();
        set_done(&mut conn, t.id, true).unwrap();
    }
    let board = query_board(
        &path,
        &BoardQuery {
            status: Some("done".into()),
            ..Default::default()
        },
        base,
    )
    .unwrap();
    assert_eq!(board.older.total, 35);
    assert_eq!(board.older.items.len(), 30);
    assert!(board.older.next_cursor.is_some());
    let page2 = query_board(
        &path,
        &BoardQuery {
            status: Some("done".into()),
            older_cursor: board.older.next_cursor.clone(),
            ..Default::default()
        },
        base,
    )
    .unwrap();
    assert_eq!(page2.older.items.len(), 5);
    let hit = query_board(
        &path,
        &BoardQuery {
            status: Some("all".into()),
            query: Some("历史 3".into()),
            ..Default::default()
        },
        base,
    )
    .unwrap();
    assert_eq!(hit.today.len(), 0);
    assert_eq!(hit.history_matches, 6);
}

#[test]
fn registry_crud_and_identity() {
    let root = temp();
    let projects = temp();
    let a_path = projects.path().join("a.db");
    let b_path = projects.path().join("b.db");
    create_db_file(&a_path, "原名").unwrap();
    let a = register_existing(root.path(), &a_path).unwrap();
    assert_eq!(a.name, "原名");
    let b = create_project(root.path(), "生活", &b_path).unwrap();
    assert_eq!(b.name, "生活");
    assert_eq!(
        create_project(root.path(), "生活", &projects.path().join("c.db"))
            .unwrap_err()
            .code,
        "PROJECT_NAME_CONFLICT"
    );
    let renamed = rename_project(root.path(), &b.id, "新生活").unwrap();
    assert_eq!(renamed.name, "新生活");
    assert_eq!(project_ref(&b_path).unwrap().name, "新生活");
    let list = list_projects(root.path()).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(
        list_projects(root.path())
            .unwrap()
            .iter()
            .find(|p| p.id == a.id)
            .unwrap()
            .name,
        "原名"
    );
    // same file registered twice is idempotent
    let again = register_existing(root.path(), &a_path).unwrap();
    assert_eq!(again.id, a.id);
}

#[test]
fn rejects_non_todo_and_newer_schema() {
    let dir = temp();
    let p = dir.path().join("plain.db");
    let conn = rusqlite::Connection::open(&p).unwrap();
    conn.execute_batch("CREATE TABLE x (id INTEGER);").unwrap();
    drop(conn);
    assert_eq!(validate_db(&p).unwrap_err().code, "NOT_A_TODO_DB");
    let p2 = dir.path().join("future.db");
    let conn = rusqlite::Connection::open(&p2).unwrap();
    conn.execute_batch("PRAGMA user_version = 99;").unwrap();
    drop(conn);
    assert_eq!(validate_db(&p2).unwrap_err().code, "SCHEMA_TOO_NEW");
    let _ = day(2026, 1, 1);
}
