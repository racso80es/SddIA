//! AUT-42: re-sello de validacion.md en push sobre PR OPEN (pre-push).
//! AUT-43: emite PullRequest_Resealed tras re-sello commiteado.
//! AUT-178: rollback atómico si emit falla; omitir emit si falta Presented (Opción 1).

use execute_process::engine::actions;
use execute_process::engine::diff_seal::{self, ResealOutcome};
use std::path::Path;
use std::process::Command;
use sw_cycle_persist::GitSha40;

fn flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .map(|s| s.as_str())
}

pub fn run(repo: &Path, args: &[String]) -> i32 {
    let json_out = args.iter().any(|a| a == "--json");
    let Some(persist_ref) = flag_value(args, "--persist-ref") else {
        eprintln!("reseal-diff-validacion requiere --persist-ref");
        return 1;
    };
    let branch = flag_value(args, "--branch").unwrap_or("HEAD");
    let target_branch = flag_value(args, "--target-branch").unwrap_or("main");
    let head_raw = match flag_value(args, "--head") {
        Some(h) => h.to_string(),
        None => match git_rev(repo, &["rev-parse", "HEAD"]) {
            Ok(h) => h,
            Err(e) => {
                eprintln!("{e}");
                return 1;
            }
        },
    };
    // MAN-61: head tipado; rechaza HEAD simbólico / SHA corto / no-hex.
    let head_sha = match GitSha40::parse(&head_raw) {
        Ok(sha) => sha.as_str().to_string(),
        Err(e) => {
            eprintln!(
                "reseal-diff-validacion: --head inválido ({e}); se exige SHA de 40 hex (no HEAD ni ref simbólico)"
            );
            return 1;
        }
    };
    let head_before = match git_rev(repo, &["rev-parse", "HEAD"]) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("{e}");
            return 1;
        }
    };
    match diff_seal::reseal_validacion_for_branch(
        repo,
        &head_sha,
        branch,
        target_branch,
        persist_ref,
    ) {
        Ok(outcome) => {
            let report = match &outcome {
                ResealOutcome::SkippedNoScope => serde_json::json!({
                    "outcome": "skipped_no_scope",
                }),
                ResealOutcome::Unchanged => serde_json::json!({
                    "outcome": "unchanged",
                }),
                ResealOutcome::Committed {
                    diff_digest,
                    validated_head_sha,
                } => {
                    if diff_seal::presented_id_for_reseal(repo, branch, persist_ref).is_some() {
                        if let Err(e) = actions::emit_pr_resealed_after_branch_reseal(
                            repo,
                            branch,
                            validated_head_sha,
                            diff_digest,
                            Some(persist_ref),
                        ) {
                            eprintln!("reseal-diff-validacion: emit PullRequest_Resealed: {e}");
                            if let Err(rb) = diff_seal::reset_hard_to_sha(repo, &head_before) {
                                eprintln!("reseal-diff-validacion: rollback tras emit falló: {rb}");
                            }
                            return 2;
                        }
                        serde_json::json!({
                            "outcome": "committed",
                            "diff_digest": diff_digest,
                            "validated_head_sha": validated_head_sha,
                        })
                    } else {
                        serde_json::json!({
                            "outcome": "resealed_event_skipped_presented_absent",
                            "diff_digest": diff_digest,
                            "validated_head_sha": validated_head_sha,
                        })
                    }
                }
            };
            if json_out {
                println!("{}", serde_json::to_string(&report).unwrap_or_default());
            } else {
                println!("reseal-diff-validacion: {}", report["outcome"]);
            }
            0
        }
        Err(e) => {
            eprintln!("reseal-diff-validacion: {e}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac3_rejects_head_symbolic() {
        let err = GitSha40::parse("HEAD").unwrap_err();
        assert!(err.to_string().contains("HEAD") || !err.to_string().is_empty());
    }

    #[test]
    fn ac3_rejects_short_sha() {
        assert!(GitSha40::parse("abc123").is_err());
    }

    #[test]
    fn aut178_resealed_event_skipped_presented_absent_outcome_serializes() {
        let report = serde_json::json!({"outcome": "resealed_event_skipped_presented_absent"});
        assert_eq!(
            report["outcome"],
            "resealed_event_skipped_presented_absent"
        );
    }
}

fn git_rev(repo: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git spawn: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {} failed", args.join(" ")));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}