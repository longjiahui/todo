use crate::error::{Result, TodoError};
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, SecondsFormat};

pub const WEEKDAYS: [&str; 7] = ["周一", "周二", "周三", "周四", "周五", "周六", "周日"];
pub const MONTHS_CN: [&str; 12] = [
    "一月",
    "二月",
    "三月",
    "四月",
    "五月",
    "六月",
    "七月",
    "八月",
    "九月",
    "十月",
    "十一月",
    "十二月",
];

pub fn today_local() -> NaiveDate {
    Local::now().date_naive()
}

pub fn now_iso() -> String {
    Local::now().to_rfc3339_opts(SecondsFormat::Secs, false)
}

pub fn parse_date(raw: &str, base: NaiveDate) -> Result<NaiveDate> {
    let s = raw.trim().to_lowercase();
    match s.as_str() {
        "today" | "今天" => return Ok(base),
        "tomorrow" | "明天" => return Ok(base + Duration::days(1)),
        "yesterday" | "昨天" => return Ok(base - Duration::days(1)),
        _ => {}
    }
    if let Some(rest) = s.strip_prefix('+').or_else(|| s.strip_prefix('-')) {
        let sign = if s.starts_with('+') { 1 } else { -1 };
        if !rest.is_empty() && rest.len() <= 4 && rest.chars().all(|c| c.is_ascii_digit()) {
            let n: i64 = rest
                .parse()
                .map_err(|_| TodoError::new("INVALID_DATE", format!("日期无效：{raw}")))?;
            return Ok(base + Duration::days(sign * n));
        }
    }
    if s.len() == 10 && s.as_bytes().get(4) == Some(&b'-') && s.as_bytes().get(7) == Some(&b'-') {
        if let Ok(d) = NaiveDate::parse_from_str(&s, "%Y-%m-%d") {
            return Ok(d);
        }
        return Err(TodoError::new(
            "INVALID_DATE",
            format!("日期不存在：{raw}（示例：2026-12-31）"),
        ));
    }
    Err(TodoError::new(
        "INVALID_DATE",
        format!("日期无效：{raw}（可用 today / tomorrow / yesterday / +N / -N / YYYY-MM-DD）"),
    ))
}

pub fn local_date_of(timestamp: &str) -> Option<NaiveDate> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(timestamp) {
        return Some(dt.with_timezone(&Local).date_naive());
    }
    if timestamp.len() >= 10 {
        return NaiveDate::parse_from_str(&timestamp[..10], "%Y-%m-%d").ok();
    }
    None
}

pub fn human_date(d: NaiveDate, base: NaiveDate) -> String {
    let delta = (d - base).num_days();
    match delta {
        0 => "今天".to_string(),
        1 => "明天".to_string(),
        2 => "后天".to_string(),
        -1 => "昨天".to_string(),
        _ if d.year() == base.year() => format!("{:02}-{:02}", d.month(), d.day()),
        _ => d.format("%Y-%m-%d").to_string(),
    }
}

pub fn due_label(d: NaiveDate, base: NaiveDate) -> String {
    let year_prefix = if d.year() == base.year() {
        String::new()
    } else {
        format!("{}-", d.year())
    };
    format!(
        "{}{:02}-{:02} {}",
        year_prefix,
        d.month(),
        d.day(),
        WEEKDAYS[d.weekday().num_days_from_monday() as usize]
    )
}
