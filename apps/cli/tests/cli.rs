use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;
use todo_core::{create_project, set_open_project_ids};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_todo")
}

fn true_exe() -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(r"C:\Windows\System32\where.exe")
    } else {
        PathBuf::from("/bin/true")
    }
}

fn setup() -> (TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("home");
    let db = dir.path().join("proj").join("work.db");
    create_project(&root, "工作台", &db).unwrap();
    (dir, root)
}

fn run<T: AsRef<std::path::Path>>(root: &T, args: &[&str]) -> Output {
    Command::new(bin())
        .env("TODO_HOME", root.as_ref())
        .env("TODO_DESKTOP_EXE", true_exe())
        .args(args)
        .output()
        .unwrap()
}

fn run_in(cwd: &Path, root: &Path, args: &[&str]) -> Output {
    Command::new(bin())
        .current_dir(cwd)
        .env("TODO_HOME", root)
        .env("TODO_DESKTOP_EXE", true_exe())
        .args(args)
        .output()
        .unwrap()
}

fn ok_json(out: Output) -> Value {
    assert!(
        out.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.ends_with('\n'));
    assert_eq!(
        text.lines().count(),
        1,
        "stdout must be one compact line: {text}"
    );
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["ok"], true);
    v["data"].clone()
}

fn err_json(out: Output) -> (i32, Value) {
    let code = out.status.code().unwrap_or(-1);
    assert!(out.stdout.is_empty(), "stdout must stay empty on error");
    let text = String::from_utf8(out.stderr).unwrap();
    assert_eq!(
        text.lines().count(),
        1,
        "stderr must be one compact line: {text}"
    );
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["ok"], false);
    (code, v["error"].clone())
}

#[test]
fn selector_rules_and_projects_rejects_selector() {
    let (dir, root) = setup();
    let empty = dir.path().join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let out = run_in(&empty, &root, &["today"]);
    let (code, err) = err_json(out);
    assert_eq!(code, 2);
    assert_eq!(err["code"], "USAGE");
    assert!(err["message"].as_str().unwrap().contains(".todo/todo.db"));

    let data = ok_json(run(&root, &["projects"]));
    assert_eq!(data["projects"].as_array().unwrap().len(), 1);
    assert_eq!(data["projects"][0]["name"], "工作台");
    assert_eq!(
        data["projects"][0]["path"],
        dir.path()
            .join("proj")
            .join("work.db")
            .to_string_lossy()
            .as_ref()
    );

    let out = run(&root, &["projects", "--project", "工作台"]);
    let (code, err) = err_json(out);
    assert_eq!(code, 2);
    assert_eq!(err["code"], "USAGE");

    let out = run(&root, &["today", "--project", "工作台"]);
    let (code, err) = err_json(out);
    assert_eq!(code, 2);
    assert_eq!(err["code"], "USAGE");

    let out = run(&root, &["--project", "工作台", "--db", "x.db", "today"]);
    let (code, err) = err_json(out);
    assert_eq!(code, 2);
    assert_eq!(err["code"], "USAGE");
}

#[test]
fn add_edit_done_reschedule_delete_roundtrip() {
    let (dir, root) = setup();
    let data = ok_json(run(
        &root,
        &[
            "--project",
            "工作台",
            "add",
            "写周报",
            "--due",
            "tomorrow",
            "--priority",
            "1",
            "--tag",
            "工作",
            "--tag",
            "#工作",
            "--note",
            "周五前同步",
        ],
    ));
    let task = &data["task"];
    let id = task["id"].as_i64().unwrap().to_string();
    assert_eq!(task["title"], "写周报");
    assert_eq!(task["priority"], 1);
    assert_eq!(task["tags"], serde_json::json!(["工作"]));
    assert_eq!(task["done"], false);
    assert!(task["completedAt"].is_null());
    assert!(task["createdAt"].as_str().unwrap().contains('T'));

    let data = ok_json(run(
        &root,
        &[
            "--project",
            "工作台",
            "edit",
            &id,
            "--title",
            "写周报（改）",
            "--clear-tags",
            "--clear-note",
            "--priority",
            "3",
        ],
    ));
    assert_eq!(data["task"]["title"], "写周报（改）");
    assert_eq!(data["task"]["tags"], serde_json::json!([]));
    assert_eq!(data["task"]["note"], "");
    assert_eq!(data["task"]["priority"], 3);

    let data = ok_json(run(&root, &["--project", "工作台", "done", &id]));
    assert_eq!(data["task"]["done"], true);
    let first_completed = data["task"]["completedAt"].clone();
    let data = ok_json(run(&root, &["--project", "工作台", "done", &id]));
    assert_eq!(data["task"]["completedAt"], first_completed);

    let (code, err) = err_json(run(
        &root,
        &["--project", "工作台", "reschedule", &id, "+2"],
    ));
    assert_eq!(code, 4);
    assert_eq!(err["code"], "TASK_DONE");

    ok_json(run(&root, &["--project", "工作台", "undo", &id]));
    let expected_due = (chrono::Local::now().date_naive() + chrono::Duration::days(2))
        .format("%Y-%m-%d")
        .to_string();
    let data = ok_json(run(
        &root,
        &["--project", "工作台", "reschedule", &id, "+2"],
    ));
    assert_eq!(data["task"]["due"], expected_due);

    let data = ok_json(run(&root, &["--project", "工作台", "delete", &id]));
    assert_eq!(data["deleted"]["id"].as_i64().unwrap().to_string(), id);
    let (code, err) = err_json(run(&root, &["--project", "工作台", "done", &id]));
    assert_eq!(code, 3);
    assert_eq!(err["code"], "TASK_NOT_FOUND");
    let _ = dir;
}

#[test]
fn errors_use_stable_codes_and_exit_codes() {
    let (dir, root) = setup();
    let (code, err) = err_json(run(
        &root,
        &["--project", "工作台", "add", "x", "--due", "2026-02-30"],
    ));
    assert_eq!((code, err["code"].as_str().unwrap()), (2, "INVALID_DATE"));
    let (code, err) = err_json(run(
        &root,
        &["--project", "工作台", "add", "x", "--priority", "9"],
    ));
    assert_eq!(
        (code, err["code"].as_str().unwrap()),
        (2, "INVALID_PRIORITY")
    );
    let (code, err) = err_json(run(&root, &["--project", "工作台", "add", "  "]));
    assert_eq!((code, err["code"].as_str().unwrap()), (2, "TITLE_EMPTY"));
    let (code, err) = err_json(run(&root, &["--project", "不存在", "today"]));
    assert_eq!(
        (code, err["code"].as_str().unwrap()),
        (3, "PROJECT_NOT_FOUND")
    );
    let (code, err) = err_json(run(
        &root,
        &[
            "--db",
            &dir.path().join("missing.db").to_string_lossy(),
            "today",
        ],
    ));
    assert_eq!((code, err["code"].as_str().unwrap()), (5, "DB_NOT_FOUND"));
    let (code, err) = err_json(run(
        &root,
        &[
            "--project",
            "工作台",
            "list",
            "--state",
            "open",
            "--done-from",
            "2026-12-01",
        ],
    ));
    assert_eq!(
        (code, err["code"].as_str().unwrap()),
        (2, "INVALID_ARGUMENT")
    );
    let (code, err) = err_json(run(&root, &["--project", "工作台", "edit", "1"]));
    assert_eq!((code, err["code"].as_str().unwrap()), (2, "NO_CHANGES"));
    let (code, err) = err_json(run(
        &root,
        &[
            "--project",
            "工作台",
            "edit",
            "1",
            "--tag",
            "a",
            "--clear-tags",
        ],
    ));
    assert_eq!(
        (code, err["code"].as_str().unwrap()),
        (2, "CONFLICTING_FLAGS")
    );
}

#[test]
fn db_selector_reads_without_registering_but_view_registers() {
    let (dir, root) = setup();
    let db = dir.path().join("proj").join("work.db");
    let db_s = db.to_string_lossy().to_string();
    // Add through --db; ordinary commands must not touch the registry.
    ok_json(run(&root, &["--db", &db_s, "add", "外部任务"]));
    let data = ok_json(run(&root, &["projects"]));
    let p = &data["projects"][0];
    assert_eq!(p["name"], "工作台");

    // Make an unregistered database.
    let other_dir = tempfile::tempdir().unwrap();
    let other_home = other_dir.path().join("home");
    let other_db = dir.path().join("proj").join("other.db");
    todo_core::create_db_file(&other_db, "外部库").unwrap();
    let other_s = other_db.to_string_lossy().to_string();
    let data = ok_json(run(&other_home, &["--db", &other_s, "add", "匿名任务"]));
    assert_eq!(data["task"]["title"], "匿名任务");
    let data = ok_json(run(&other_home, &["projects"]));
    assert_eq!(data["projects"].as_array().unwrap().len(), 0);

    // view on a valid --db registers it and reports opened; an existing open window reports focused.
    let data = ok_json(run(&other_home, &["--db", &other_s, "view"]));
    assert_eq!(data["outcome"], "opened");
    assert_eq!(data["project"]["name"], "外部库");
    let data = ok_json(run(&other_home, &["projects"]));
    let projects = data["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 1);
    let id = projects[0]["id"].as_str().unwrap().to_string();
    // Stale open ids without a running desktop must not report "focused".
    set_open_project_ids(&other_home, std::slice::from_ref(&id)).unwrap();
    let data = ok_json(run(&other_home, &["--db", &other_s, "view"]));
    assert_eq!(data["outcome"], "opened");
    // With the desktop lock held, an already-open project reports "focused".
    let _lock = todo_core::acquire_desktop_lock(&other_home).unwrap();
    let data = ok_json(run(&other_home, &["--db", &other_s, "view"]));
    assert_eq!(data["outcome"], "focused");
}

#[test]
fn missing_desktop_reports_view_failed() {
    let (dir, root) = setup();
    let out = Command::new(bin())
        .env("TODO_HOME", root.as_path())
        .env("TODO_DESKTOP_EXE", dir.path().join("nope.exe"))
        .args(["--project", "工作台", "view"])
        .output()
        .unwrap();
    let (code, err) = err_json(out);
    assert_eq!(code, 5);
    assert_eq!(err["code"], "VIEW_FAILED");
}

#[test]
fn list_cursor_is_bound_to_filters_and_stdout_is_clean() {
    let (dir, root) = setup();
    let _ = dir;
    for i in 0..3 {
        ok_json(run(
            &root,
            &[
                "--project",
                "工作台",
                "add",
                &format!("任务 {i}"),
                "--tag",
                "工作",
            ],
        ));
    }
    let data = ok_json(run(
        &root,
        &[
            "--project",
            "工作台",
            "list",
            "--state",
            "open",
            "--limit",
            "2",
        ],
    ));
    assert_eq!(data["items"].as_array().unwrap().len(), 2);
    let cursor = data["nextCursor"].as_str().unwrap().to_string();
    let data = ok_json(run(
        &root,
        &[
            "--project",
            "工作台",
            "list",
            "--state",
            "open",
            "--limit",
            "2",
            "--cursor",
            &cursor,
        ],
    ));
    assert_eq!(data["items"].as_array().unwrap().len(), 1);
    assert!(data["nextCursor"].is_null());
    let (code, err) = err_json(run(
        &root,
        &[
            "--project",
            "工作台",
            "list",
            "--state",
            "open",
            "--query",
            "任务",
            "--cursor",
            &cursor,
        ],
    ));
    assert_eq!((code, err["code"].as_str().unwrap()), (2, "INVALID_CURSOR"));
    let help = run(&root, &["--help"]);
    assert!(help.status.success());
    let help_text = String::from_utf8_lossy(&help.stdout);
    assert!(help_text.contains("todo"));
    assert!(help_text.contains("init"));
}

#[test]
fn init_creates_local_db_in_git_root_without_registering() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let repo = dir.path().join("我的仓库");
    let sub = repo.join("a").join("b");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::create_dir_all(repo.join(".git")).unwrap();

    let data = ok_json(run_in(&sub, &home, &["init"]));
    assert_eq!(data["created"], true);
    assert_eq!(data["project"]["name"], "我的仓库");
    let db = repo.join(".todo").join("todo.db");
    assert!(db.is_file());
    assert_eq!(data["project"]["path"], data["path"]);
    assert_eq!(
        std::fs::canonicalize(&db).unwrap(),
        std::fs::canonicalize(PathBuf::from(data["path"].as_str().unwrap())).unwrap()
    );
    assert!(!repo.join(".gitignore").exists());

    // Registry is untouched by init.
    let data = ok_json(run_in(&sub, &home, &["projects"]));
    assert_eq!(data["projects"].as_array().unwrap().len(), 0);

    // A second init refuses to overwrite the existing database.
    let (code, err) = err_json(run_in(&sub, &home, &["init"]));
    assert_eq!(code, 5);
    assert_eq!(err["code"], "PROJECT_PATH_EXISTS");

    // init rejects selectors.
    let (code, err) = err_json(run_in(&sub, &home, &["--project", "x", "init"]));
    assert_eq!(code, 2);
    assert_eq!(err["code"], "USAGE");
    let (code, err) = err_json(run_in(&sub, &home, &["--db", "x.db", "init"]));
    assert_eq!(code, 2);
    assert_eq!(err["code"], "USAGE");
}

#[test]
fn init_name_defaults_truncates_and_validates() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let plain = dir.path().join("无git目录");
    std::fs::create_dir_all(&plain).unwrap();
    let data = ok_json(run_in(&plain, &home, &["init"]));
    assert_eq!(data["project"]["name"], "无git目录");
    assert!(plain.join(".todo").join("todo.db").is_file());

    let long = dir.path().join("a".repeat(90));
    std::fs::create_dir_all(&long).unwrap();
    let data = ok_json(run_in(&long, &home, &["init"]));
    assert_eq!(
        data["project"]["name"].as_str().unwrap().chars().count(),
        80
    );

    let named = dir.path().join("named");
    std::fs::create_dir_all(&named).unwrap();
    let data = ok_json(run_in(&named, &home, &["init", "--name", "  自定义项目  "]));
    assert_eq!(data["project"]["name"], "自定义项目");

    let bad = dir.path().join("bad");
    std::fs::create_dir_all(&bad).unwrap();
    let (code, err) = err_json(run_in(&bad, &home, &["init", "--name", "  "]));
    assert_eq!(code, 2);
    assert_eq!(err["code"], "INVALID_TITLE");
    assert!(!bad.join(".todo").join("todo.db").exists());
}

#[test]
fn local_db_is_auto_discovered_from_cwd_until_git_boundary() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let repo = dir.path().join("repo");
    let sub = repo.join("nested").join("deeper");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::create_dir_all(repo.join(".git")).unwrap();

    // No local database and no selector.
    let (code, err) = err_json(run_in(&sub, &home, &["today"]));
    assert_eq!(code, 2);
    assert_eq!(err["code"], "USAGE");
    assert!(err["message"].as_str().unwrap().contains("init"));

    ok_json(run_in(&repo, &home, &["init", "--name", "本地项目"]));
    let data = ok_json(run_in(&sub, &home, &["add", "本地任务", "--tag", "仓库"]));
    let id = data["task"]["id"].as_i64().unwrap().to_string();
    assert_eq!(data["task"]["title"], "本地任务");
    let data = ok_json(run_in(&sub, &home, &["today"]));
    assert_eq!(data["project"]["name"], "本地项目");
    assert_eq!(data["stats"]["dueToday"], 1);
    let data = ok_json(run_in(&sub, &home, &["list", "--state", "open"]));
    assert_eq!(data["items"].as_array().unwrap().len(), 1);
    ok_json(run_in(&sub, &home, &["done", &id]));
    let data = ok_json(run_in(&sub, &home, &["list", "--state", "done"]));
    assert_eq!(data["items"].as_array().unwrap().len(), 1);

    // Ordinary commands never register the local database.
    let data = ok_json(run_in(&sub, &home, &["projects"]));
    assert_eq!(data["projects"].as_array().unwrap().len(), 0);

    // A nested git repo must not borrow the parent repo's local database.
    let outer = dir.path().join("outer");
    let inner_sub = outer.join("inner").join("sub");
    std::fs::create_dir_all(&inner_sub).unwrap();
    std::fs::create_dir_all(outer.join(".git")).unwrap();
    std::fs::create_dir_all(outer.join("inner").join(".git")).unwrap();
    ok_json(run_in(&outer, &home, &["init"]));
    let (code, err) = err_json(run_in(&inner_sub, &home, &["today"]));
    assert_eq!(code, 2);
    assert_eq!(err["code"], "USAGE");
    let data = ok_json(run_in(&outer, &home, &["today"]));
    assert_eq!(data["project"]["name"], "outer");
}

#[test]
fn explicit_selectors_override_local_db_and_view_registers_it() {
    let (dir, root) = setup();
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    ok_json(run_in(&repo, &root, &["init", "--name", "本地库"]));
    ok_json(run_in(&repo, &root, &["add", "本地任务"]));

    let data = ok_json(run_in(&repo, &root, &["list"]));
    assert_eq!(data["items"][0]["title"], "本地任务");

    // --project overrides the local database.
    ok_json(run_in(
        &repo,
        &root,
        &["--project", "工作台", "add", "登记任务"],
    ));
    let data = ok_json(run_in(&repo, &root, &["--project", "工作台", "list"]));
    assert_eq!(data["items"].as_array().unwrap().len(), 1);
    assert_eq!(data["items"][0]["title"], "登记任务");

    // --db overrides the local database.
    let other_db = dir.path().join("proj").join("other.db");
    todo_core::create_db_file(&other_db, "外部库").unwrap();
    let other_s = other_db.to_string_lossy().to_string();
    ok_json(run_in(&repo, &root, &["--db", &other_s, "add", "外部任务"]));
    let data = ok_json(run_in(&repo, &root, &["--db", &other_s, "list"]));
    assert_eq!(data["items"].as_array().unwrap().len(), 1);
    assert_eq!(data["items"][0]["title"], "外部任务");

    // view without selector registers and opens the local database.
    let before = ok_json(run_in(&repo, &root, &["projects"]));
    assert_eq!(before["projects"].as_array().unwrap().len(), 1);
    let data = ok_json(run_in(&repo, &root, &["view"]));
    assert_eq!(data["outcome"], "opened");
    assert_eq!(data["project"]["name"], "本地库");
    assert_eq!(data["registered"], true);
    let after = ok_json(run_in(&repo, &root, &["projects"]));
    let projects = after["projects"].as_array().unwrap();
    assert_eq!(projects.len(), 2);
    assert!(projects.iter().any(|p| p["name"] == "本地库"));
}
