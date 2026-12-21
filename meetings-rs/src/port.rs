//! The Rust port of `packages/core/src/meetings/`.
//!
//! `showCalendarStatusRetry` returns what its `&&`/`||` chain evaluates to in JS, so a
//! non-boolean flag comes back as itself (e.g. `undefined` for a missing field).

#![forbid(unsafe_code)]

use crate::js;
use serde_json::Value;

fn is_nullish(value: &Value) -> bool {
    value.is_null() || js::is_undefined(value)
}

/// `value.key` on a non-nullish value: `undefined` when absent.
fn prop(value: &Value, key: &str) -> Value {
    match value {
        Value::Object(map) if !js::is_undefined(value) => {
            map.get(key).cloned().unwrap_or_else(js::undefined)
        }
        Value::Array(items) if key == "length" => Value::from(items.len()),
        _ => js::undefined(),
    }
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::Number(_) => js::as_number(value).is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::Object(_) if js::is_undefined(value) => false,
        Value::Object(_) => js::as_number(value).is_none_or(|n| n != 0.0 && !n.is_nan()),
        Value::Array(_) => true,
    }
}

/// Port of `showCalendarStatusRetry` (`packages/core/src/meetings/calendar-availability.ts:2`).
pub fn show_calendar_status_retry(status: serde_json::Value) -> Result<serde_json::Value, String> {
    if is_nullish(&status) {
        let what = if status.is_null() {
            "null"
        } else {
            "undefined"
        };
        return Err(format!(
            "TypeError: Cannot read properties of {what} (reading 'data')"
        ));
    }
    let data = prop(&status, "data");
    let available = if is_nullish(&data) {
        js::undefined()
    } else {
        prop(&data, "available")
    };
    if !js::is_undefined(&available) {
        return Ok(Value::Bool(false));
    }
    let is_error = prop(&status, "isError");
    if truthy(&is_error) {
        return Ok(is_error);
    }
    let is_fetched = prop(&status, "isFetched");
    if !truthy(&is_fetched) {
        return Ok(is_fetched);
    }
    Ok(prop(&status, "isFetching"))
}
