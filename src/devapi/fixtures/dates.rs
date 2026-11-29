//! Relative dates in fixture JSON. A string that starts with `@` and a sign is a date:
//!
//! - `@-3d 08:10` a moment: 08:10 local time, three journal days before;
//! - `@-3d 08:10 local` the same with its UTC offset (mood check-ins keep it);
//! - `@-3d` a day; `@-2h` a moment two hours before.

use crate::domain::journal::journal_day;
use jiff::civil::{Date, Time};
use jiff::{SignedDuration, Timestamp, ToSpan};
use serde_json::Value;

/// What [`resolve`] could not read.
fn unreadable(text: &str) -> String {
    format!("`{text}` is not a fixture date")
}

fn is_date(text: &str) -> bool {
    text.starts_with("@-") || text.starts_with("@+")
}

/// `value` with every relative date in it replaced by the one it names as of `now`.
pub fn resolve(value: Value, now: Timestamp) -> Result<Value, String> {
    Ok(match value {
        Value::String(text) if is_date(&text) => Value::String(resolve_text(&text, now)?),
        Value::Array(items) => Value::Array(items.into_iter().map(|item| resolve(item, now)).collect::<Result<_, _>>()?),
        Value::Object(map) => Value::Object(map.into_iter().map(|(key, item)| Ok((key, resolve(item, now)?))).collect::<Result<_, String>>()?),
        other => other,
    })
}

fn resolve_text(text: &str, now: Timestamp) -> Result<String, String> {
    let mut parts = text.trim_start_matches('@').split(' ');
    let offset = parts.next().unwrap_or_default();
    if let Some(hours) = offset.strip_suffix('h') {
        let hours: i64 = hours.parse().map_err(|_| unreadable(text))?;
        return Ok((now + SignedDuration::from_hours(hours)).to_string());
    }
    let days: i64 = offset.strip_suffix('d').and_then(|days| days.parse().ok()).ok_or_else(|| unreadable(text))?;
    let day = day_at(now, days).ok_or_else(|| unreadable(text))?;
    let Some(time) = parts.next() else { return Ok(day.to_string()) };
    let time: Time = format!("{time}:00").parse().map_err(|_| unreadable(text))?;
    let moment = day.to_datetime(time).to_zoned_datetime(jiff::tz::TimeZone::system()).map_err(|_| unreadable(text))?;
    Ok(match parts.next() {
        Some("local") => crate::time::offset_rfc3339(&moment),
        _ => moment.timestamp().to_string(),
    })
}

/// The journal day `days` after the one of `now`.
fn day_at(now: Timestamp, days: i64) -> Option<Date> {
    journal_day(&crate::time::local(now)).checked_add(days.days()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn dates_count_from_now_and_other_values_stay() {
        let now = crate::time::utc(2026, 11, 27, 12, 0, 0);
        let today = journal_day(&crate::time::local(now));
        let resolved = resolve(json!({ "day": "@-2d", "at": "@-2h", "list": ["@+1d", "@arya", 3] }), now).expect("read");
        assert_eq!(resolved["day"], json!(today.checked_sub(2.days()).expect("a day").to_string()));
        assert_eq!(resolved["at"], json!("2026-11-27T10:00:00Z"));
        assert_eq!(resolved["list"], json!([today.checked_add(1.days()).expect("a day").to_string(), "@arya", 3]));
        let moment = resolve(json!("@-1d 08:10"), now).expect("read");
        let moment: Timestamp = moment.as_str().and_then(|text| text.parse().ok()).expect("a timestamp");
        assert_eq!(crate::time::local(moment).strftime("%H:%M").to_string(), "08:10");
        assert!(resolve(json!("@-1d 08:10 local"), now).is_ok());
        assert!(resolve(json!("@-yesterday"), now).is_err());
    }
}
