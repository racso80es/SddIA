//! Contrato común `list_issues` (AUT-271).
//! Params aditivos, fusión de etiquetas y metadatos fail-closed.

use serde::Serialize;
use serde_json::{json, Value};

pub const DEFAULT_MAX_PAGES: u32 = 50;
pub const DEFAULT_MAX_ITEMS: usize = 1000;
pub const DEFAULT_PAGE_SIZE: i64 = 20;
pub const MAX_PAGE_SIZE: i64 = 20;

const OPEN_STATE_TYPES: &[&str] = &["backlog", "unstarted", "started"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListIssuesParams {
    pub paginate_all: bool,
    pub only_open: bool,
    pub state_types: Option<Vec<String>>,
    pub label: Option<String>,
    pub labels: Vec<String>,
    pub max_pages: u32,
    pub max_items: usize,
    pub first: i64,
    pub after: Option<String>,
}

impl Default for ListIssuesParams {
    fn default() -> Self {
        Self {
            paginate_all: false,
            only_open: false,
            state_types: None,
            label: None,
            labels: Vec::new(),
            max_pages: DEFAULT_MAX_PAGES,
            max_items: DEFAULT_MAX_ITEMS,
            first: DEFAULT_PAGE_SIZE,
            after: None,
        }
    }
}

impl ListIssuesParams {
    pub fn from_value(value: &Value) -> Self {
        let mut params = Self::default();
        params.paginate_all = field_bool(value, "paginate_all").unwrap_or(false);
        params.only_open = field_bool(value, "only_open").unwrap_or(false);
        params.state_types = field_string_list(value, "state_types");
        params.label = field_string(value, "label");
        params.labels = field_string_list(value, "labels").unwrap_or_default();
        params.max_pages = field_u32(value, "max_pages").unwrap_or(DEFAULT_MAX_PAGES);
        params.max_items = field_usize(value, "max_items").unwrap_or(DEFAULT_MAX_ITEMS);
        params.first = clamp_first(field_i64(value, "first"));
        params.after = field_string(value, "after");
        params
    }

    pub fn merged_labels(&self) -> Vec<String> {
        merged_labels(self.label.as_deref(), &self.labels)
    }

    /// `None` = sin filtro de tipo. `Some([])` = intersección vacía (cero ítems).
    pub fn effective_state_types(&self) -> Option<Vec<String>> {
        let requested = self.state_types.as_ref().filter(|v| !v.is_empty());
        match (self.only_open, requested) {
            (false, None) => None,
            (true, None) => Some(OPEN_STATE_TYPES.iter().map(|s| (*s).to_string()).collect()),
            (false, Some(types)) => Some(types.clone()),
            (true, Some(types)) => {
                let open: Vec<&str> = OPEN_STATE_TYPES.to_vec();
                Some(
                    types
                        .iter()
                        .filter(|t| open.iter().any(|o| *o == t.as_str()))
                        .cloned()
                        .collect(),
                )
            }
        }
    }
}

pub fn merged_labels(label: Option<&str>, labels: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for raw in labels {
        push_unique(&mut out, raw);
    }
    if let Some(raw) = label {
        push_unique(&mut out, raw);
    }
    out
}

fn push_unique(out: &mut Vec<String>, raw: &str) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return;
    }
    if out.iter().any(|e| e == trimmed) {
        return;
    }
    out.push(trimmed.to_string());
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ListIssuesPageInfo {
    pub has_next_page: bool,
    pub end_cursor: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ListIssuesResult {
    pub items: Vec<Value>,
    pub pages_fetched: u32,
    pub total_returned: usize,
    pub list_truncated: bool,
    pub page_info: ListIssuesPageInfo,
}

impl ListIssuesResult {
    pub fn assemble(
        items: Vec<Value>,
        pages_fetched: u32,
        list_truncated: bool,
        has_next_page: bool,
        end_cursor: Option<String>,
    ) -> Self {
        let total_returned = items.len();
        Self {
            items,
            pages_fetched,
            total_returned,
            list_truncated,
            page_info: ListIssuesPageInfo {
                has_next_page,
                end_cursor,
            },
        }
    }

    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or_else(|_| json!({}))
    }
}

fn lookup<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value
        .get(key)
        .or_else(|| value.get("request").and_then(|inner| inner.get(key)))
}

fn field_bool(value: &Value, key: &str) -> Option<bool> {
    lookup(value, key).and_then(|v| v.as_bool())
}

fn field_string(value: &Value, key: &str) -> Option<String> {
    lookup(value, key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn field_string_list(value: &Value, key: &str) -> Option<Vec<String>> {
    let raw = lookup(value, key)?;
    let arr = raw.as_array()?;
    let items: Vec<String> = arr
        .iter()
        .filter_map(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect();
    if items.is_empty() {
        None
    } else {
        Some(items)
    }
}

fn field_u32(value: &Value, key: &str) -> Option<u32> {
    let raw = lookup(value, key)?;
    if raw.is_null() {
        return None;
    }
    let n = raw.as_u64().or_else(|| raw.as_i64().filter(|n| *n >= 0).map(|n| n as u64))?;
    u32::try_from(n).ok()
}

fn field_usize(value: &Value, key: &str) -> Option<usize> {
    let raw = lookup(value, key)?;
    if raw.is_null() {
        return None;
    }
    let n = raw.as_u64().or_else(|| raw.as_i64().filter(|n| *n >= 0).map(|n| n as u64))?;
    usize::try_from(n).ok()
}

fn field_i64(value: &Value, key: &str) -> Option<i64> {
    let raw = lookup(value, key)?;
    if let Some(n) = raw.as_i64() {
        return Some(n);
    }
    raw.as_u64().and_then(|n| i64::try_from(n).ok())
}

fn clamp_first(raw: Option<i64>) -> i64 {
    match raw {
        Some(n) if n > 0 => n.min(MAX_PAGE_SIZE),
        _ => DEFAULT_PAGE_SIZE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aut271_list_issues_params_defaults() {
        let params = ListIssuesParams::from_value(&json!({}));
        assert!(!params.paginate_all);
        assert!(!params.only_open);
        assert_eq!(params.state_types, None);
        assert_eq!(params.label, None);
        assert!(params.labels.is_empty());
        assert_eq!(params.max_pages, 50);
        assert_eq!(params.max_items, 1000);
        assert_eq!(params.first, 20);
        assert_eq!(params.after, None);

        let clamped = ListIssuesParams::from_value(&json!({
            "paginate_all": true,
            "only_open": true,
            "first": 100,
            "max_pages": 3,
            "max_items": 7,
            "after": "cur-1",
            "state_types": ["started", "completed"]
        }));
        assert!(clamped.paginate_all);
        assert!(clamped.only_open);
        assert_eq!(clamped.first, 20);
        assert_eq!(clamped.max_pages, 3);
        assert_eq!(clamped.max_items, 7);
        assert_eq!(clamped.after.as_deref(), Some("cur-1"));
        assert_eq!(
            clamped.effective_state_types(),
            Some(vec!["started".to_string()])
        );

        let zero = ListIssuesParams::from_value(&json!({"first": 0}));
        assert_eq!(zero.first, 20);
        let five = ListIssuesParams::from_value(&json!({"first": 5}));
        assert_eq!(five.first, 5);
    }

    #[test]
    fn aut271_merged_labels_dedupe() {
        let merged = merged_labels(Some("hu"), &["pbi".into(), "hu".into(), " pbi ".into(), "bug".into()]);
        assert_eq!(merged, vec!["pbi".to_string(), "hu".to_string(), "bug".to_string()]);
        let params = ListIssuesParams::from_value(&json!({
            "label": "kaizen",
            "labels": ["pbi", "kaizen"]
        }));
        assert_eq!(
            params.merged_labels(),
            vec!["pbi".to_string(), "kaizen".to_string()]
        );
        assert!(merged_labels(None, &[]).is_empty());
    }

    #[test]
    fn aut271_result_shape_serialization() {
        let result = ListIssuesResult::assemble(
            vec![json!({"issue_ref": "AUT-1"})],
            2,
            true,
            true,
            Some("cursor-2".into()),
        );
        let value = result.to_value();
        assert_eq!(value["pages_fetched"], 2);
        assert_eq!(value["total_returned"], 1);
        assert_eq!(value["list_truncated"], true);
        assert_eq!(value["page_info"]["has_next_page"], true);
        assert_eq!(value["page_info"]["end_cursor"], "cursor-2");
        assert_eq!(value["items"][0]["issue_ref"], "AUT-1");
        assert_eq!(result.total_returned, result.items.len());
    }
}
