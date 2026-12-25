//! Shared presentation of app-server account usage in the CLI and TUI.

use serde_json::{Value, json};

use crate::config::Target;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AccountUsageSnapshot {
    pub raw: Value,
    pub plan: String,
    pub credits: String,
    pub limit_reached: String,
    pub reset_credits: Option<i64>,
    pub spend: Vec<String>,
    pub rows: Vec<AccountUsageRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AccountUsageRow {
    pub limit: String,
    pub window: String,
    pub used: String,
    pub reached: String,
    pub resets: String,
    pub duration: String,
}

pub(crate) fn usage_output(target: &Target, result: Value) -> Value {
    json!({
        "server": target.server,
        "rateLimits": result["rateLimits"],
        "rateLimitsByLimitId": result["rateLimitsByLimitId"],
        "rateLimitResetCredits": result["rateLimitResetCredits"],
    })
}

pub(crate) fn account_usage_snapshot(result: Value) -> AccountUsageSnapshot {
    let snapshots = account_usage_snapshots(&result);
    let summary = usage_summary_snapshot(&result, &snapshots);
    let plan = summary
        .and_then(|snapshot| snapshot["planType"].as_str())
        .unwrap_or("unknown")
        .to_string();
    let credits = summary
        .and_then(|snapshot| snapshot.get("credits"))
        .map(format_credits)
        .unwrap_or_else(|| "unknown".to_string());
    let limit_reached = summary
        .map(summary_limit_reached)
        .unwrap_or_else(|| "unknown".to_string());
    let spend = snapshots
        .iter()
        .filter_map(|(key, snapshot)| spend_line(key, snapshot))
        .collect();
    let reset_credits = result["rateLimitResetCredits"]["availableCount"].as_i64();
    let rows = snapshots
        .iter()
        .flat_map(|(limit_key, snapshot)| account_usage_window_rows(limit_key, snapshot))
        .collect();
    AccountUsageSnapshot {
        raw: result,
        plan,
        credits,
        limit_reached,
        reset_credits,
        spend,
        rows,
    }
}

fn usage_summary_snapshot<'a>(
    result: &'a Value,
    snapshots: &'a [(String, &'a Value)],
) -> Option<&'a Value> {
    if !result["rateLimits"].is_null() {
        Some(&result["rateLimits"])
    } else {
        snapshots.first().map(|(_, snapshot)| *snapshot)
    }
}

fn account_usage_snapshots(result: &Value) -> Vec<(String, &Value)> {
    let mut snapshots = result["rateLimitsByLimitId"]
        .as_object()
        .map(|by_id| {
            by_id
                .iter()
                .map(|(limit_id, snapshot)| (limit_id.clone(), snapshot))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    snapshots.sort_by(|left, right| left.0.cmp(&right.0));
    if snapshots.is_empty() && !result["rateLimits"].is_null() {
        let fallback_id = result["rateLimits"]["limitId"]
            .as_str()
            .unwrap_or("codex")
            .to_string();
        snapshots.push((fallback_id, &result["rateLimits"]));
    }
    snapshots
}

fn account_usage_window_rows(limit_key: &str, snapshot: &Value) -> Vec<AccountUsageRow> {
    let limit = usage_limit_label(limit_key, snapshot);
    let reached = snapshot["rateLimitReachedType"]
        .as_str()
        .unwrap_or("none")
        .to_string();
    ["primary", "secondary"]
        .into_iter()
        .filter_map(|window_name| {
            let window = snapshot.get(window_name)?;
            if window.is_null() {
                return None;
            }
            Some(AccountUsageRow {
                limit: limit.clone(),
                window: window_name.to_string(),
                used: format_used_percent(&window["usedPercent"]),
                reached: reached.clone(),
                resets: format_usage_epoch(window["resetsAt"].as_i64()),
                duration: format_duration_mins(window["windowDurationMins"].as_i64()),
            })
        })
        .collect()
}

fn usage_limit_label(limit_key: &str, snapshot: &Value) -> String {
    let limit_id = snapshot["limitId"].as_str().unwrap_or(limit_key);
    match snapshot["limitName"].as_str() {
        Some(name) if name != limit_id => format!("{name} ({limit_id})"),
        Some(name) => name.to_string(),
        None => limit_id.to_string(),
    }
}

fn format_credits(credits: &Value) -> String {
    if credits["unlimited"].as_bool().unwrap_or(false) {
        return "unlimited".to_string();
    }
    match (
        credits["hasCredits"].as_bool(),
        credits["balance"]
            .as_str()
            .filter(|balance| !balance.is_empty()),
    ) {
        (Some(true), Some(balance)) => balance.to_string(),
        (Some(true), None) => "available".to_string(),
        (Some(false), Some(balance)) => format!("depleted ({balance})"),
        (Some(false), None) => "depleted".to_string(),
        (None, Some(balance)) => balance.to_string(),
        (None, None) => "unknown".to_string(),
    }
}

fn format_used_percent(value: &Value) -> String {
    if let Some(percent) = value.as_i64() {
        return format!("{percent}%");
    }
    if let Some(percent) = value.as_f64() {
        return format!("{percent:.0}%");
    }
    "unknown".to_string()
}

fn format_usage_epoch(timestamp: Option<i64>) -> String {
    let Some(timestamp) = timestamp else {
        return "unknown".to_string();
    };
    chrono::DateTime::from_timestamp(timestamp, 0)
        .map(|value| {
            value
                .with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string()
        })
        .unwrap_or_else(|| timestamp.to_string())
}

fn format_duration_mins(minutes: Option<i64>) -> String {
    match minutes {
        Some(1) => "1 min".to_string(),
        Some(minutes) => format!("{minutes} mins"),
        None => "unknown".to_string(),
    }
}

// A spend cap is independent of the rolling rate limits. A rounded 0%
// remaining is not evidence that the provider has stopped serving requests.
fn summary_limit_reached(snapshot: &Value) -> String {
    let rate = snapshot["rateLimitReachedType"].as_str();
    match (rate, snapshot["spendControlReached"].as_bool()) {
        (Some(reason), Some(true)) => format!("{reason}, spend control"),
        (Some(reason), _) => reason.to_string(),
        (None, Some(true)) => "spend control".to_string(),
        (None, None) if !snapshot["individualLimit"].is_null() => "unknown".to_string(),
        _ => "none".to_string(),
    }
}

fn spend_line(key: &str, snapshot: &Value) -> Option<String> {
    let spend = snapshot.get("individualLimit")?.as_object()?;
    // Keep provider precision and the literal "unlimited" cap.
    let field = |name| spend.get(name).and_then(Value::as_str).unwrap_or("unknown");
    let unit = match field("unit") {
        "usd" => "USD",
        "credit" => "credits",
        other => other,
    };
    let reached = match snapshot["spendControlReached"].as_bool() {
        Some(true) => "yes",
        Some(false) => "no",
        None => "unknown",
    };
    Some(format!(
        "{}  {} / {} {unit}  reached {reached}  resets {}",
        usage_limit_label(key, snapshot),
        field("used"),
        field("limit"),
        format_usage_epoch(spend.get("resetsAt").and_then(Value::as_i64)),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provider_usage(limit: &str, reached: Value, remaining: i32) -> Value {
        let provider = json!({
            "limitId": "gateway", "limitName": "Gateway",
            "primary": null, "secondary": null, "rateLimitReachedType": null,
            "spendControlReached": reached,
            "individualLimit": {
                "used": "12.3456789", "limit": limit, "unit": "usd",
                "remainingPercent": remaining, "resetsAt": 1796083200,
            },
        });
        json!({"rateLimits": provider, "rateLimitsByLimitId": {"gateway": provider}})
    }

    #[test]
    fn provider_cap_uses_reported_status_even_when_remaining_rounds_to_zero() {
        for (cap, reached, status, summary) in [
            ("12.35", json!(false), "no", "none"),
            ("0.00", json!(true), "yes", "spend control"),
            ("12.35", Value::Null, "unknown", "unknown"),
        ] {
            let snapshot = account_usage_snapshot(provider_usage(cap, reached, 0));
            assert_eq!(snapshot.limit_reached, summary);
            assert_eq!(snapshot.spend.len(), 1);
            assert!(snapshot.spend[0].contains(&format!(
                "12.3456789 / {cap} USD  reached {status}  resets "
            )));
            assert!(snapshot.rows.is_empty());
            assert!(snapshot.reset_credits.is_none());
        }
    }

    #[test]
    fn absent_limits_and_a_reported_spend_block_have_distinct_summaries() {
        let empty =
            account_usage_snapshot(json!({"rateLimits": null, "rateLimitsByLimitId": null}));
        assert_eq!(empty.limit_reached, "unknown");
        assert!(empty.spend.is_empty() && empty.rows.is_empty());

        let blocked = account_usage_snapshot(json!({
            "rateLimits": {
                "primary": null, "secondary": null,
                "individualLimit": null, "spendControlReached": true
            }
        }));
        assert_eq!(blocked.limit_reached, "spend control");
        assert!(blocked.spend.is_empty() && blocked.rows.is_empty());
        assert!(blocked.reset_credits.is_none());
    }

    #[test]
    fn unlimited_spend_preserves_the_amount_without_a_percentage() {
        let snapshot = account_usage_snapshot(provider_usage("unlimited", json!(false), 100));
        assert!(snapshot.spend[0].contains("12.3456789 / unlimited USD"));
        assert!(!snapshot.spend[0].contains('%'));
    }

    #[test]
    fn spend_and_rolling_limits_are_independent() {
        let snapshot = account_usage_snapshot(json!({
            "rateLimits": {
                "primary": {"usedPercent": 100},
                "rateLimitReachedType": "rate_limit_reached",
                "individualLimit": {"unit": "credit", "used": "4", "limit": "4"},
                "spendControlReached": true,
            },
        }));
        assert_eq!(snapshot.limit_reached, "rate_limit_reached, spend control");
        assert!(snapshot.spend[0].contains("4 / 4 credits"));
        assert_eq!(snapshot.rows[0].used, "100%");
        assert_eq!(snapshot.rows[0].reached, "rate_limit_reached");
    }
}
