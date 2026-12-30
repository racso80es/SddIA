//! Filtro ventana/scope sobre git_log_stat preinyectado.

use crate::clock::{parse, UtcInstant};
use crate::error::AuditKitError;
use crate::ops::{GitCommitStatDto, GitFileStatDto};
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub struct GitWindowCounters {
    pub commits_input: u32,
    pub commits_in_window: u32,
    pub commits_dropped_out_of_window: u32,
    pub commits_dropped_out_of_scope: u32,
}

pub fn filter(
    commits: &[GitCommitStatDto],
    since: UtcInstant,
    until: UtcInstant,
    scope_paths: &[String],
) -> Result<(Value, GitWindowCounters), AuditKitError> {
    let mut counters = GitWindowCounters {
        commits_input: commits.len() as u32,
        ..Default::default()
    };
    let since_s = since.epoch_secs;
    let until_s = until.epoch_secs;
    let mut kept: Vec<(UtcInstant, GitCommitStatDto)> = Vec::new();
    for (idx, c) in commits.iter().enumerate() {
        let at = parse(&c.committed_at).map_err(|_| {
            AuditKitError::RequestInvalid(format!("git_log_stat[{idx}].committed_at"))
        })?;
        if at.epoch_secs <= since_s || at.epoch_secs > until_s {
            counters.commits_dropped_out_of_window += 1;
            continue;
        }
        let mut files: Vec<GitFileStatDto> = c.files.clone();
        if !scope_paths.is_empty() {
            files.retain(|f| scope_match(&f.path, scope_paths));
        }
        if files.is_empty() && !scope_paths.is_empty() {
            counters.commits_dropped_out_of_scope += 1;
            continue;
        }
        files.sort_by(|a, b| a.path.cmp(&b.path));
        let mut cc = c.clone();
        cc.files = files;
        counters.commits_in_window += 1;
        kept.push((at, cc));
    }
    kept.sort_by(|a, b| {
        b.0.epoch_secs
            .cmp(&a.0.epoch_secs)
            .then_with(|| a.1.sha.as_str().cmp(b.1.sha.as_str()))
    });
    let commits_json: Vec<Value> = kept
        .iter()
        .map(|(_, c)| {
            json!({
                "sha": c.sha.as_str(),
                "committed_at": c.committed_at,
                "subject": c.subject,
                "files": c.files.iter().map(|f| json!({
                    "path": f.path,
                    "insertions": f.insertions,
                    "deletions": f.deletions,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let mut touched: BTreeMap<String, (u32, u32, u32)> = BTreeMap::new();
    for (_, c) in &kept {
        for f in &c.files {
            let e = touched.entry(f.path.clone()).or_insert((0, 0, 0));
            e.0 += 1;
            e.1 += f.insertions;
            e.2 += f.deletions;
        }
    }
    let files_touched: Vec<Value> = touched
        .iter()
        .map(|(path, (commits, ins, del))| {
            json!({
                "path": path,
                "commits": commits,
                "insertions": ins,
                "deletions": del,
            })
        })
        .collect();
    let git = json!({
        "commits_input": counters.commits_input,
        "commits_in_window": counters.commits_in_window,
        "commits_dropped_out_of_window": counters.commits_dropped_out_of_window,
        "commits_dropped_out_of_scope": counters.commits_dropped_out_of_scope,
        "commits": commits_json,
        "files_touched": files_touched,
    });
    Ok((git, counters))
}

fn scope_match(path: &str, scope_paths: &[String]) -> bool {
    for p in scope_paths {
        if path == p.as_str() || path.starts_with(&format!("{p}/")) {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use sddia_audit_contracts::git_sha40::GitSha40;

    fn sha() -> GitSha40 {
        GitSha40::parse("0123456789abcdef0123456789abcdef01234567").unwrap()
    }

    #[test]
    fn git_window_and_scope_filter() {
        let since = parse("2026-01-01T00:00:00Z").unwrap();
        let until = parse("2026-12-31T23:59:59Z").unwrap();
        let commits = vec![
            GitCommitStatDto {
                sha: sha(),
                committed_at: "2026-06-01T12:00:00Z".into(),
                subject: "a".into(),
                files: vec![GitFileStatDto {
                    path: "SddIA/toolsx/foo".into(),
                    insertions: 1,
                    deletions: 0,
                }],
            },
            GitCommitStatDto {
                sha: sha(),
                committed_at: "2026-06-02T12:00:00Z".into(),
                subject: "b".into(),
                files: vec![GitFileStatDto {
                    path: "SddIA/tools/foo".into(),
                    insertions: 1,
                    deletions: 0,
                }],
            },
        ];
        let (git, c) = filter(
            &commits,
            since,
            until,
            &["SddIA/tools".to_string()],
        )
        .unwrap();
        assert_eq!(c.commits_dropped_out_of_scope, 1);
        assert_eq!(git["commits_in_window"], 1);
    }
}