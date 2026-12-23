use serde::Serialize;
use serde_json::{json, Value};
use std::fmt;

#[derive(Debug, Clone, Serialize)]
pub struct TodoError {
    pub code: &'static str,
    pub message: String,
    pub details: Value,
}

pub type Result<T> = std::result::Result<T, TodoError>;

impl TodoError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: json!({}),
        }
    }

    pub fn with_details(code: &'static str, message: impl Into<String>, details: Value) -> Self {
        Self {
            code,
            message: message.into(),
            details,
        }
    }

    pub fn exit_code(&self) -> i32 {
        match self.code {
            "USAGE" | "TITLE_EMPTY" | "INVALID_TITLE" | "INVALID_DATE" | "INVALID_PRIORITY"
            | "INVALID_TAG" | "NO_CHANGES" | "CONFLICTING_FLAGS" | "INVALID_CURSOR"
            | "INVALID_ARGUMENT" => 2,
            "PROJECT_NOT_FOUND" | "TASK_NOT_FOUND" => 3,
            "TASK_DONE"
            | "DB_BUSY"
            | "PROJECT_OPEN"
            | "PROJECT_OPEN_OTHER"
            | "PROJECT_NAME_CONFLICT" => 4,
            "DB_NOT_FOUND"
            | "NOT_A_TODO_DB"
            | "SCHEMA_TOO_NEW"
            | "DB_CORRUPT"
            | "READ_ONLY"
            | "WRITE_FAILED"
            | "VIEW_FAILED"
            | "REGISTRY_CORRUPT"
            | "PROJECT_PATH_EXISTS"
            | "FILE_IO"
            | "DUPLICATE_PROJECT"
            | "TRASH_FAILED"
            | "MIGRATION_FAILED"
            | "INVALID_PATH" => 5,
            _ => 1,
        }
    }
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for TodoError {}

pub fn db_error(err: rusqlite::Error) -> TodoError {
    use rusqlite::ErrorCode;
    if let rusqlite::Error::SqliteFailure(e, _) = &err {
        match e.code {
            ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => {
                return TodoError::new("DB_BUSY", "数据库正被另一个进程使用，请稍后重试");
            }
            ErrorCode::ReadOnly => {
                return TodoError::new("READ_ONLY", "数据库文件当前为只读，无法写入");
            }
            ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase => {
                return TodoError::new("DB_CORRUPT", "数据库文件已损坏，无法读取");
            }
            _ => {}
        }
    }
    TodoError::new("WRITE_FAILED", format!("数据库操作失败：{err}"))
}
