use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub due: String,
    pub priority: i64,
    pub tags: Vec<String>,
    pub note: String,
    pub done: bool,
    pub completed_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRef {
    pub id: String,
    pub name: String,
    pub path: String,
    pub revision: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Stats {
    pub due_today: u32,
    pub overdue: u32,
    pub done_today: u32,
    pub total: u32,
    pub remaining: u32,
    pub percent: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TodayBoard {
    pub project: ProjectRef,
    pub date: String,
    pub stats: Stats,
    pub overdue: Vec<Task>,
    pub today: Vec<Task>,
    pub done: Vec<Task>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct NewTask {
    pub title: String,
    pub due: Option<String>,
    pub priority: Option<i64>,
    pub tags: Vec<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct TaskPatch {
    pub title: Option<String>,
    pub due: Option<String>,
    pub priority: Option<i64>,
    pub tags: Option<Vec<String>>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ListFilter {
    pub state: Option<String>,
    pub tag: Option<String>,
    pub query: Option<String>,
    pub done_from: Option<String>,
    pub done_to: Option<String>,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskPage {
    pub items: Vec<Task>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardQuery {
    /// all | open | done
    pub status: Option<String>,
    pub tag: Option<String>,
    pub query: Option<String>,
    pub older_cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterCounts {
    pub all: u32,
    pub open: u32,
    pub done: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OlderPage {
    pub total: u32,
    pub items: Vec<Task>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpcomingGroup {
    pub date: String,
    pub label: String,
    pub human: String,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TagOption {
    pub name: String,
    pub open_count: u32,
    pub total: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardView {
    pub project: ProjectRef,
    pub date: String,
    pub weekday: String,
    pub date_label: String,
    pub day_number: String,
    pub month_cn: String,
    pub year: String,
    pub stats: Stats,
    pub counts: FilterCounts,
    pub overdue: Vec<Task>,
    pub today: Vec<Task>,
    pub completed_today: Vec<Task>,
    pub upcoming_groups: Vec<UpcomingGroup>,
    pub older: OlderPage,
    pub tag_options: Vec<TagOption>,
    pub history_matches: u32,
    pub all_tags: Vec<TagOption>,
}
