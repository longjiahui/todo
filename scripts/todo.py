#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Project-scoped daily todo CLI. Data lives in <cwd>/.todos/todos.db."""

from __future__ import annotations

import argparse
import json
import re
import sqlite3
import sys
import webbrowser
from datetime import date, datetime, timedelta
from pathlib import Path

WEEKDAYS = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"]
MONTHS_CN = [
    "一月", "二月", "三月", "四月", "五月", "六月",
    "七月", "八月", "九月", "十月", "十一月", "十二月",
]
PRIORITY_LABEL = {1: "P1", 2: "P2", 3: "P3"}
PRIORITY_NAME = {1: "高", 2: "中", 3: "低"}
PRIORITY_ALIASES = {
    "high": 1, "h": 1, "p1": 1, "1": 1, "高": 1,
    "med": 2, "medium": 2, "m": 2, "p2": 2, "2": 2, "中": 2, "normal": 2,
    "low": 3, "l": 3, "p3": 3, "3": 3, "低": 3,
}
DATE_ALIASES = {
    "today": 0, "今天": 0, "t": 0, "0": 0,
    "tomorrow": 1, "明天": 1, "tmr": 1, "tom": 1, "+1": 1,
    "后天": 2, "+2": 2,
    "yesterday": -1, "昨天": -1, "-1": -1,
}

SCHEMA = """
CREATE TABLE IF NOT EXISTS tasks (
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
CREATE INDEX IF NOT EXISTS idx_tasks_open_due ON tasks (done, due_date);
CREATE INDEX IF NOT EXISTS idx_tasks_completed ON tasks (completed_at);
PRAGMA user_version = 1;
"""


class TodoError(Exception):
    """User-facing error."""


# ---------------------------------------------------------------------------
# Store
# ---------------------------------------------------------------------------

def todos_dir() -> Path:
    return Path.cwd() / ".todos"


def ensure_store() -> Path:
    folder = todos_dir()
    folder.mkdir(parents=True, exist_ok=True)
    ignore = folder / ".gitignore"
    if not ignore.exists():
        ignore.write_text("*\n!.gitignore\n", encoding="utf-8")
    return folder


def connect() -> sqlite3.Connection:
    folder = ensure_store()
    con = sqlite3.connect(str(folder / "todos.db"), timeout=5)
    con.row_factory = sqlite3.Row
    con.execute("PRAGMA busy_timeout = 5000")
    con.executescript(SCHEMA)
    return con


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------

def emit(text: str = "") -> None:
    print(text, flush=True)


def today() -> date:
    return date.today()


def now_str() -> str:
    return datetime.now().strftime("%Y-%m-%d %H:%M:%S")


def parse_date(raw: str) -> date:
    s = (raw or "").strip().lower()
    base = today()
    if s in DATE_ALIASES:
        return base + timedelta(days=DATE_ALIASES[s])
    m = re.fullmatch(r"([+-])(\d{1,4})", s)
    if m:
        n = int(m.group(2))
        return base + timedelta(days=n if m.group(1) == "+" else -n)
    if re.fullmatch(r"\d{4}-\d{2}-\d{2}", s):
        try:
            return date.fromisoformat(s)
        except ValueError:
            raise TodoError(f"日期不存在：{raw}（示例：2026-12-31）")
    raise TodoError(f"日期无效：{raw}（用 today / tomorrow / +N / YYYY-MM-DD）")


def human_date(d: date, ref: date | None = None) -> str:
    ref = ref or today()
    delta = (d - ref).days
    if delta == 0:
        return "今天"
    if delta == 1:
        return "明天"
    if delta == 2:
        return "后天"
    if delta == -1:
        return "昨天"
    if d.year == ref.year:
        return f"{d.month:02d}-{d.day:02d}"
    return d.isoformat()


def parse_priority(raw: str) -> int:
    s = (raw or "").strip().lower()
    if s in PRIORITY_ALIASES:
        return PRIORITY_ALIASES[s]
    raise TodoError(f"优先级无效：{raw}（用 high / med / low）")


def normalize_tags(raw: str) -> str:
    seen: list[str] = []
    for part in re.split(r"[,，;；]+", raw or ""):
        tag = part.strip().lstrip("#").strip()
        if tag and tag not in seen:
            seen.append(tag)
    return ",".join(seen)


def row_tags(row: sqlite3.Row) -> list[str]:
    return [t for t in (row["tags"] or "").split(",") if t]


def tag_suffix(row: sqlite3.Row) -> str:
    return " ".join("#" + t for t in row_tags(row))


def fmt_task_line(row: sqlite3.Row, id_width: int, marker: str, suffix: str = "") -> str:
    parts = [f"  {marker}  #{row['id']:<{id_width}}  {row['title']}"]
    if suffix:
        parts.append(suffix)
    tags = tag_suffix(row)
    if tags:
        parts.append(tags)
    return "  ".join(parts)


def fetch_tasks_by_ids(con: sqlite3.Connection, ids: list[int]) -> list[sqlite3.Row]:
    unique = list(dict.fromkeys(ids))
    placeholders = ",".join("?" for _ in unique)
    rows = {
        row["id"]: row
        for row in con.execute(f"SELECT * FROM tasks WHERE id IN ({placeholders})", unique)
    }
    missing = [str(i) for i in unique if i not in rows]
    if missing:
        raise TodoError("找不到任务：" + " ".join("#" + i for i in missing))
    return [rows[i] for i in unique]


# ---------------------------------------------------------------------------
# Commands
# ---------------------------------------------------------------------------

def cmd_today(args: argparse.Namespace) -> None:
    con = connect()
    ref = today()
    ref_iso = ref.isoformat()
    rows = con.execute("SELECT * FROM tasks ORDER BY id").fetchall()

    overdue: list[sqlite3.Row] = []
    today_tasks: list[sqlite3.Row] = []
    done_today: list[sqlite3.Row] = []
    upcoming_7 = 0
    later = 0

    for row in rows:
        due = date.fromisoformat(row["due_date"])
        if row["done"]:
            if (row["completed_at"] or "")[:10] == ref_iso:
                done_today.append(row)
            continue
        if due < ref:
            overdue.append(row)
        elif due == ref:
            today_tasks.append(row)
        elif due <= ref + timedelta(days=7):
            upcoming_7 += 1
        else:
            later += 1

    overdue.sort(key=lambda r: (r["priority"], r["due_date"], r["id"]))
    today_tasks.sort(key=lambda r: (r["priority"], r["id"]))
    done_today.sort(key=lambda r: (r["completed_at"] or "", r["id"]), reverse=True)

    total = len(overdue) + len(today_tasks) + len(done_today)
    done_count = len(done_today)
    head = f"{ref_iso} {WEEKDAYS[ref.weekday()]}"
    if total:
        percent = (done_count * 100 + total // 2) // total
        filled = (done_count * 10 + total // 2) // total
        bar = "#" * filled + "-" * (10 - filled)
        emit(f"{head} | 完成 {done_count}/{total} [{bar}] {percent}%")
    else:
        emit(head)

    id_width = max([len(str(r["id"])) for r in overdue + today_tasks + done_today] + [1])

    if overdue:
        emit(f"\n逾期 ({len(overdue)})")
        for row in overdue:
            days = (ref - date.fromisoformat(row["due_date"])).days
            emit(fmt_task_line(row, id_width, PRIORITY_LABEL[row["priority"]], f"[逾期 {days} 天]"))

    if today_tasks:
        emit(f"\n今天 ({len(today_tasks)})")
        for row in today_tasks:
            emit(fmt_task_line(row, id_width, PRIORITY_LABEL[row["priority"]]))

    if done_today:
        emit(f"\n已完成 ({len(done_today)})")
        for row in done_today:
            clock = (row["completed_at"] or "")[11:16]
            emit(fmt_task_line(row, id_width, "[x]", f"({clock})" if clock else ""))

    if total == 0:
        emit("今天没有待办。")

    tail = []
    if upcoming_7:
        tail.append(f"未来 7 天 {upcoming_7} 条")
    if later:
        tail.append(f"更晚 {later} 条")
    if tail:
        emit("\n" + " | ".join(tail))


def cmd_add(args: argparse.Namespace) -> None:
    titles = [t.strip() for t in args.titles if t and t.strip()]
    if not titles:
        raise TodoError("任务标题不能为空")
    due = parse_date(args.date)
    priority = parse_priority(args.priority)
    tags = normalize_tags(args.tag or "")
    note = (args.note or "").strip()
    now = now_str()
    con = connect()
    with con:
        for title in titles:
            cur = con.execute(
                "INSERT INTO tasks (title, due_date, priority, tags, note, done, created_at, updated_at) "
                "VALUES (?, ?, ?, ?, ?, 0, ?, ?)",
                (title, due.isoformat(), priority, tags, note, now, now),
            )
            task_id = cur.lastrowid
            line = f"+ #{task_id}  {title}  ({human_date(due, today())}, {PRIORITY_LABEL[priority]})"
            if tags:
                line += "  " + " ".join("#" + t for t in tags.split(","))
            emit(line)


def cmd_done(args: argparse.Namespace) -> None:
    con = connect()
    rows = fetch_tasks_by_ids(con, args.ids)
    now = now_str()
    with con:
        for row in rows:
            if row["done"]:
                emit(f"[x] #{row['id']} 已经是完成状态  {row['title']}")
                continue
            con.execute(
                "UPDATE tasks SET done = 1, completed_at = ?, updated_at = ? WHERE id = ?",
                (now, now, row["id"]),
            )
            emit(f"[x] #{row['id']} 完成  {row['title']}")


def cmd_undo(args: argparse.Namespace) -> None:
    con = connect()
    rows = fetch_tasks_by_ids(con, args.ids)
    now = now_str()
    with con:
        for row in rows:
            if not row["done"]:
                emit(f"[ ] #{row['id']} 本来就没完成  {row['title']}")
                continue
            con.execute(
                "UPDATE tasks SET done = 0, completed_at = NULL, updated_at = ? WHERE id = ?",
                (now, row["id"]),
            )
            emit(f"[ ] #{row['id']} 撤销完成  {row['title']}")


def cmd_mv(args: argparse.Namespace) -> None:
    new_due = parse_date(args.date)
    con = connect()
    rows = fetch_tasks_by_ids(con, args.ids)
    now = now_str()
    with con:
        for row in rows:
            con.execute(
                "UPDATE tasks SET due_date = ?, updated_at = ? WHERE id = ?",
                (new_due.isoformat(), now, row["id"]),
            )
            emit(f"> #{row['id']} 改期到 {human_date(new_due, today())} ({new_due.isoformat()})  {row['title']}")


def cmd_edit(args: argparse.Namespace) -> None:
    con = connect()
    row = fetch_tasks_by_ids(con, [args.id])[0]
    updates: dict[str, object] = {}
    if args.title is not None:
        title = args.title.strip()
        if not title:
            raise TodoError("标题不能为空")
        updates["title"] = title
    if args.date is not None:
        updates["due_date"] = parse_date(args.date).isoformat()
    if args.priority is not None:
        updates["priority"] = parse_priority(args.priority)
    if args.tag is not None:
        updates["tags"] = normalize_tags(args.tag)
    if args.note is not None:
        updates["note"] = args.note.strip()
    if not updates:
        raise TodoError("没有指定要修改的字段（--title / -d / -p / -t / -n）")
    updates["updated_at"] = now_str()

    assignments = ", ".join(f"{key} = ?" for key in updates)
    with con:
        con.execute(f"UPDATE tasks SET {assignments} WHERE id = ?", list(updates.values()) + [row["id"]])

    fresh = con.execute("SELECT * FROM tasks WHERE id = ?", (row["id"],)).fetchone()
    due = date.fromisoformat(fresh["due_date"])
    line = f"~ #{fresh['id']} 已更新  {fresh['title']}  ({human_date(due, today())}, {PRIORITY_LABEL[fresh['priority']]})"
    tags = tag_suffix(fresh)
    if tags:
        line += "  " + tags
    emit(line)


def cmd_rm(args: argparse.Namespace) -> None:
    con = connect()
    rows = fetch_tasks_by_ids(con, args.ids)
    with con:
        for row in rows:
            con.execute("DELETE FROM tasks WHERE id = ?", (row["id"],))
            emit(f"- #{row['id']} 已删除  {row['title']}")


def cmd_show(args: argparse.Namespace) -> None:
    con = connect()
    row = fetch_tasks_by_ids(con, [args.id])[0]
    ref = today()
    due = date.fromisoformat(row["due_date"])
    status = "已完成" if row["done"] else "未完成"
    due_note = human_date(due, ref)
    if not row["done"] and due < ref:
        due_note += f"，逾期 {(ref - due).days} 天"
    emit(f"#{row['id']}  {row['title']}")
    emit(f"状态: {status}")
    emit(f"日期: {due.isoformat()} ({due_note})")
    emit(f"优先级: {PRIORITY_LABEL[row['priority']]} ({PRIORITY_NAME[row['priority']]})")
    tags = row_tags(row)
    if tags:
        emit("标签: " + " ".join("#" + t for t in tags))
    if row["note"]:
        note_lines = row["note"].splitlines()
        emit(f"备注: {note_lines[0]}")
        for line in note_lines[1:]:
            emit(f"      {line}")
    emit(f"创建: {row['created_at']}")
    if row["done"] and row["completed_at"]:
        emit(f"完成: {row['completed_at']}")


def cmd_list(args: argparse.Namespace) -> None:
    con = connect()
    ref = today()
    rows = con.execute("SELECT * FROM tasks ORDER BY id").fetchall()

    if args.done:
        rows = [r for r in rows if r["done"]]
    elif not args.all:
        rows = [r for r in rows if not r["done"]]

    tag_filter = (args.tag or "").strip().lstrip("#")
    if tag_filter:
        rows = [r for r in rows if tag_filter in row_tags(r)]

    query = (args.q or "").strip().lower()
    if query:
        rows = [
            r for r in rows
            if query in (
                r["title"] + " " + r["note"] + " " + r["tags"].replace(",", " ") + " " + tag_suffix(r)
            ).lower()
        ]

    if args.done:
        rows.sort(key=lambda r: (r["completed_at"] or "", r["id"]), reverse=True)
    else:
        open_rows = sorted(
            (r for r in rows if not r["done"]),
            key=lambda r: (r["due_date"], r["priority"], r["id"]),
        )
        done_rows = sorted(
            (r for r in rows if r["done"]),
            key=lambda r: (r["completed_at"] or "", r["id"]),
            reverse=True,
        )
        rows = open_rows + done_rows

    total = len(rows)
    limit = args.limit
    shown = rows if limit <= 0 else rows[:limit]
    done_total = sum(1 for r in rows if r["done"])

    scope = "已完成" if args.done else ("全部" if args.all else "未完成")
    filters = []
    if tag_filter:
        filters.append("#" + tag_filter)
    if query:
        filters.append(f"“{args.q.strip()}”")
    filter_note = ("  " + " ".join(filters)) if filters else ""
    header = f"{scope}{filter_note} | {total} 条"
    if args.all and done_total:
        header += f"（已完成 {done_total}）"
    emit(header)

    if not shown:
        emit("没有匹配的任务。")
        return

    id_width = max(len(str(r["id"])) for r in shown)
    for row in shown:
        due = date.fromisoformat(row["due_date"])
        if row["done"]:
            completed = row["completed_at"] or ""
            when = completed[5:16] if completed.startswith(str(ref.year)) else completed[:16]
            line = fmt_task_line(row, id_width, "[x]", f"完成 {when}".strip())
        else:
            date_text = due.isoformat() if due.year != ref.year else f"{due.month:02d}-{due.day:02d}"
            if due == ref:
                date_text += " 今天"
            elif due == ref + timedelta(days=1):
                date_text += " 明天"
            elif due < ref:
                date_text += f" 逾期{(ref - due).days}天"
            else:
                date_text += " " + WEEKDAYS[due.weekday()]
            line = fmt_task_line(row, id_width, PRIORITY_LABEL[row["priority"]], date_text)
        if args.notes and row["note"]:
            note = row["note"].replace("\n", " ")
            if len(note) > 80:
                note = note[:77] + "..."
            line += f"  // {note}"
        emit(line)

    if len(shown) < total:
        emit(f"... 还有 {total - len(shown)} 条（--limit 0 显示全部）")


# ---------------------------------------------------------------------------
# HTML board
# ---------------------------------------------------------------------------

def serialize_task(row: sqlite3.Row, ref: date) -> dict:
    due = date.fromisoformat(row["due_date"])
    completed = row["completed_at"] or ""
    year_prefix = "" if due.year == ref.year else f"{due.year}-"
    return {
        "id": row["id"],
        "title": row["title"],
        "priority": row["priority"],
        "priority_label": PRIORITY_LABEL[row["priority"]],
        "priority_name": PRIORITY_NAME[row["priority"]],
        "tags": row_tags(row),
        "note": row["note"] or "",
        "due_date": row["due_date"],
        "due_label": f"{year_prefix}{due.month:02d}-{due.day:02d} {WEEKDAYS[due.weekday()]}",
        "due_human": human_date(due, ref),
        "done": bool(row["done"]),
        "completed_at": completed,
        "completed_time": completed[11:16] if len(completed) >= 16 else "",
        "completed_label": completed[5:16] if completed.startswith(str(ref.year)) else completed[:16],
        "overdue_days": 0,
        "days_until": 0,
    }


def build_board_data(con: sqlite3.Connection) -> dict:
    ref = today()
    ref_iso = ref.isoformat()
    rows = con.execute("SELECT * FROM tasks ORDER BY id").fetchall()

    overdue: list[dict] = []
    today_tasks: list[dict] = []
    done_today: list[dict] = []
    upcoming: list[dict] = []
    upcoming_7 = 0
    later = 0

    for row in rows:
        due = date.fromisoformat(row["due_date"])
        item = serialize_task(row, ref)
        if row["done"]:
            if (row["completed_at"] or "")[:10] == ref_iso:
                done_today.append(item)
            continue
        if due < ref:
            item["overdue_days"] = (ref - due).days
            overdue.append(item)
        elif due == ref:
            today_tasks.append(item)
        else:
            days = (due - ref).days
            item["days_until"] = days
            item["due_human"] = {1: "明天", 2: "后天"}.get(days, f"{days} 天后")
            upcoming.append(item)
            if days <= 7:
                upcoming_7 += 1
            else:
                later += 1

    overdue.sort(key=lambda x: (x["priority"], x["due_date"], x["id"]))
    today_tasks.sort(key=lambda x: (x["priority"], x["id"]))
    done_today.sort(key=lambda x: (x["completed_at"], x["id"]), reverse=True)
    upcoming.sort(key=lambda x: (x["due_date"], x["priority"], x["id"]))

    groups: list[dict] = []
    for item in upcoming:
        if not groups or groups[-1]["date"] != item["due_date"]:
            groups.append({
                "date": item["due_date"],
                "label": item["due_label"],
                "human": item["due_human"],
                "tasks": [],
            })
        groups[-1]["tasks"].append(item)

    total = len(overdue) + len(today_tasks) + len(done_today)
    done_count = len(done_today)
    percent = (done_count * 100 + total // 2) // total if total else 0

    return {
        "generated_at": datetime.now().strftime("%Y-%m-%d %H:%M"),
        "today": ref_iso,
        "weekday": WEEKDAYS[ref.weekday()],
        "date_label": f"{ref.year}年{ref.month}月{ref.day}日",
        "day_number": f"{ref.day:02d}",
        "month_cn": MONTHS_CN[ref.month - 1],
        "year": str(ref.year),
        "overdue": overdue,
        "today_tasks": today_tasks,
        "completed_today": done_today,
        "upcoming_groups": groups,
        "stats": {
            "open_today": len(today_tasks),
            "overdue": len(overdue),
            "done_today": done_count,
            "total_today": total,
            "percent": percent,
            "upcoming_7": upcoming_7,
            "upcoming_all": len(upcoming),
            "later": later,
        },
    }


def asset_path(name: str) -> Path:
    return Path(__file__).resolve().parent.parent / "assets" / name


def render_board_html(data: dict) -> str:
    template_path = asset_path("board.html")
    app_path = asset_path("app.js")
    if not template_path.exists():
        raise TodoError(f"缺少看板模板：{template_path}")
    if not app_path.exists():
        raise TodoError(f"缺少看板脚本：{app_path}")
    template = template_path.read_text(encoding="utf-8")
    app_js = app_path.read_text(encoding="utf-8")
    payload = json.dumps(data, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c")
    return template.replace("__TODO_APP_JS__", app_js).replace("__TODO_DATA_JSON__", payload)


def cmd_view(args: argparse.Namespace) -> None:
    con = connect()
    data = build_board_data(con)
    html = render_board_html(data)
    out = todos_dir() / "board.html"
    out.write_text(html, encoding="utf-8")

    opened = False
    if not args.no_open:
        try:
            opened = bool(webbrowser.open(out.resolve().as_uri()))
        except Exception:
            opened = False
    emit(f"看板: {out.resolve()}" + ("  (已在浏览器打开)" if opened else ""))


# ---------------------------------------------------------------------------
# CLI
# ---------------------------------------------------------------------------

def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="todo.py",
        description="项目级每日待办：数据保存在当前工作目录的 .todos/todos.db。",
        epilog=(
            "示例:\n"
            "  todo.py                                    查看今天（默认）\n"
            "  todo.py add \"写周报\" -p high -t 工作\n"
            "  todo.py add \"买牛奶\" -d tomorrow -t 生活\n"
            "  todo.py done 3 5\n"
            "  todo.py mv 4 today\n"
            "  todo.py view                               生成并打开看板\n"
        ),
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    sub = parser.add_subparsers(dest="cmd", metavar="命令")

    p = sub.add_parser("today", help="查看今天：逾期 / 今天 / 已完成（默认命令）")
    p.set_defaults(func=cmd_today)

    p = sub.add_parser("add", help="添加任务（默认今天，可一次加多个标题）")
    p.add_argument("titles", nargs="+", metavar="标题", help="任务标题，可多个")
    p.add_argument("-d", "--date", default="today", metavar="日期",
                   help="today / tomorrow / +N / YYYY-MM-DD，默认 today")
    p.add_argument("-p", "--priority", default="med", metavar="优先级",
                   help="high / med / low，默认 med")
    p.add_argument("-t", "--tag", default="", metavar="标签", help="标签，逗号分隔，如 工作,周报")
    p.add_argument("-n", "--note", default="", metavar="备注", help="备注")
    p.set_defaults(func=cmd_add)

    p = sub.add_parser("done", help="标记完成（可多个 ID）")
    p.add_argument("ids", nargs="+", type=int, metavar="ID")
    p.set_defaults(func=cmd_done)

    p = sub.add_parser("undo", help="撤销完成（可多个 ID）")
    p.add_argument("ids", nargs="+", type=int, metavar="ID")
    p.set_defaults(func=cmd_undo)

    p = sub.add_parser("mv", aliases=["move"], help="改期（可多个 ID）")
    p.add_argument("ids", nargs="+", type=int, metavar="ID")
    p.add_argument("date", metavar="日期", help="today / tomorrow / +N / YYYY-MM-DD")
    p.set_defaults(func=cmd_mv)

    p = sub.add_parser("edit", help="修改标题 / 日期 / 优先级 / 标签 / 备注")
    p.add_argument("id", type=int, metavar="ID")
    p.add_argument("--title", default=None, metavar="标题")
    p.add_argument("-d", "--date", default=None, metavar="日期")
    p.add_argument("-p", "--priority", default=None, metavar="优先级")
    p.add_argument("-t", "--tag", default=None, metavar="标签", help="逗号分隔；传空字符串清空")
    p.add_argument("-n", "--note", default=None, metavar="备注", help="传空字符串清空")
    p.set_defaults(func=cmd_edit)

    p = sub.add_parser("rm", help="删除任务（不可恢复，可多个 ID）")
    p.add_argument("ids", nargs="+", type=int, metavar="ID")
    p.set_defaults(func=cmd_rm)

    p = sub.add_parser("show", help="查看单条任务详情（含备注）")
    p.add_argument("id", type=int, metavar="ID")
    p.set_defaults(func=cmd_show)

    p = sub.add_parser("list", aliases=["ls"], help="列出任务，可筛选")
    p.add_argument("--all", action="store_true", help="包含已完成")
    p.add_argument("--done", action="store_true", help="只看已完成")
    p.add_argument("--tag", default="", metavar="标签", help="按标签精确筛选")
    p.add_argument("-q", "--q", default="", metavar="关键词", help="搜索标题 / 备注 / 标签")
    p.add_argument("--limit", type=int, default=50, metavar="N", help="最多显示 N 条，0 为不限，默认 50")
    p.add_argument("--notes", action="store_true", help="附带显示备注摘要")
    p.set_defaults(func=cmd_list)

    p = sub.add_parser("view", aliases=["board"], help="生成今日看板 HTML（.todos/board.html，只读）")
    p.add_argument("--no-open", action="store_true", help="只生成，不自动打开浏览器")
    p.set_defaults(func=cmd_view)

    return parser


def configure_output() -> None:
    """Use UTF-8 when piped to a harness; keep the console encoding for real terminals."""
    for stream in (sys.stdout, sys.stderr):
        try:
            if not stream.isatty():
                stream.reconfigure(encoding="utf-8", errors="replace")
            else:
                stream.reconfigure(errors="replace")
        except Exception:
            pass


def main(argv: list[str] | None = None) -> int:
    configure_output()

    parser = build_parser()
    args_list = list(sys.argv[1:] if argv is None else argv)
    if not args_list:
        args_list = ["today"]
    args = parser.parse_args(args_list)
    if not hasattr(args, "func"):
        parser.print_help()
        return 0

    try:
        args.func(args)
    except TodoError as exc:
        print(f"错误: {exc}", file=sys.stderr)
        return 2
    except sqlite3.Error as exc:
        print(f"数据库错误: {exc}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
