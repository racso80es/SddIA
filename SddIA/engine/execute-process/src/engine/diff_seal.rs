//! Sello de diff en `{persist_ref}/validacion.md` (AUT-36 CA-3 / AUT-39).
//! Resolución de paths vía `sw-cycle-persist` / `cycle_persist` (MAN-61).

use crate::core::parser::parse_frontmatter_from_str;
#[cfg(test)]
use crate::core::parser::parse_frontmatter;
use crate::engine::apto_coherence;
use crate::engine::cycle_persist::{self, PersistRef};
use sw_cycle_persist::ArtifactFsPort;
use crate::engine::item_lifecycle_frontmatter::seal_markdown;
use crate::engine::qa_attestation::tree_sha_for_commit;
use serde_json::{json, Value as JsonValue};
use serde_yaml::Value as YamlValue;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffSeal {
    pub validated_base_sha: String,
    pub validated_head_sha: String,
    pub validated_tree_sha: String,
    pub diff_digest: String,
}

fn git_output(repo: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git spawn: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn persist_rel(repo: &Path, persist_ref: &str) -> String {
    let trimmed = persist_ref.trim();
    if Path::new(trimmed).is_absolute() {
        Path::new(trimmed)
            .strip_prefix(repo)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| trimmed.to_string())
    } else {
        trimmed.trim_start_matches("./").to_string()
    }
}

fn validacion_rel(repo: &Path, persist_ref: &str) -> String {
    format!("{}/validacion.md", persist_rel(repo, persist_ref).trim_end_matches('/'))
}

pub fn compute_diff_seal(
    repo: &Path,
    branch: &str,
    target_branch: &str,
    persist_ref: &str,
) -> Result<DiffSeal, String> {
    let head_sha = git_output(
        repo,
        &[
            "rev-parse",
            "--verify",
            &format!("refs/heads/{branch}"),
        ],
    )
    .or_else(|_| git_output(repo, &["rev-parse", "--verify", "HEAD"]))?;
    compute_diff_seal_at_head(repo, &head_sha, target_branch, persist_ref)
}

pub fn compute_diff_seal_at_head(
    repo: &Path,
    head_sha: &str,
    target_branch: &str,
    persist_ref: &str,
) -> Result<DiffSeal, String> {
    let tree_sha = tree_sha_for_commit(repo, head_sha)?;
    let merge_base = git_output(
        repo,
        &[
            "merge-base",
            &format!("origin/{target_branch}"),
            head_sha,
        ],
    )
    .or_else(|_| git_output(repo, &["merge-base", target_branch, head_sha]))?;
    let digest = recompute_digest_excluding_validacion(repo, &merge_base, head_sha, persist_ref)?;
    Ok(DiffSeal {
        validated_base_sha: merge_base,
        validated_head_sha: head_sha.to_string(),
        validated_tree_sha: tree_sha,
        diff_digest: digest,
    })
}

const SEAL_KEYS: [&str; 4] = [
    "validated_base_sha",
    "validated_head_sha",
    "validated_tree_sha",
    "diff_digest",
];

fn load_frontmatter_at(
    repo: &Path,
    head_sha: &str,
    rel: &str,
) -> Result<std::collections::HashMap<String, YamlValue>, String> {
    let raw = git_output(repo, &["show", &format!("{head_sha}:{rel}")])?;
    parse_frontmatter_from_str(&raw)
}

pub fn read_seal_from_validacion_at(
    repo: &Path,
    head_sha: &str,
    persist_ref: &str,
) -> Result<Option<DiffSeal>, String> {
    let rel = validacion_rel(repo, persist_ref);
    let fm = match load_frontmatter_at(repo, head_sha, &rel) {
        Ok(f) => f,
        Err(_) => return Ok(None),
    };
    let mut any = false;
    let mut values: [String; 4] = std::array::from_fn(|_| String::new());
    for (i, key) in SEAL_KEYS.iter().enumerate() {
        if let Some(v) = fm.get(*key).and_then(|x| x.as_str()) {
            let t = v.trim();
            if !t.is_empty() {
                any = true;
                values[i] = t.to_string();
            }
        }
    }
    if !any {
        return Ok(None);
    }
    Ok(Some(DiffSeal {
        validated_base_sha: values[0].clone(),
        validated_head_sha: values[1].clone(),
        validated_tree_sha: values[2].clone(),
        diff_digest: values[3].clone(),
    }))
}

pub fn read_seal_from_validacion(
    repo: &Path,
    persist_ref: &str,
) -> Result<Option<DiffSeal>, String> {
    let head = git_output(repo, &["rev-parse", "HEAD"])?;
    read_seal_from_validacion_at(repo, &head, persist_ref)
}

pub fn validacion_requires_ci_seal_check_at(
    repo: &Path,
    head_sha: &str,
    persist_ref: &str,
) -> Result<bool, String> {
    let rel = validacion_rel(repo, persist_ref);
    let fm = match load_frontmatter_at(repo, head_sha, &rel) {
        Ok(f) => f,
        Err(_) => return Ok(false),
    };
    if read_seal_from_validacion_at(repo, head_sha, persist_ref)?.is_some() {
        return Ok(true);
    }
    let global_v = fm
        .get("global")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .eq_ignore_ascii_case("APTO");
    Ok(global_v)
}

pub fn validacion_requires_ci_seal_check(
    repo: &Path,
    persist_ref: &str,
) -> Result<bool, String> {
    let head = git_output(repo, &["rev-parse", "HEAD"])?;
    validacion_requires_ci_seal_check_at(repo, &head, persist_ref)
}

pub fn verify_diff_seal_at_head(
    repo: &Path,
    head_sha: &str,
    target_branch: &str,
    persist_ref: &str,
) -> Result<(), String> {
    if !validacion_requires_ci_seal_check_at(repo, head_sha, persist_ref)? {
        return Ok(());
    }
    let path = validacion_rel(repo, persist_ref);
    let fm = load_frontmatter_at(repo, head_sha, &path)?;
    for key in SEAL_KEYS {
        let present = fm
            .get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .is_some();
        if !present {
            return Err(format!(
                "{path}: falta campo de sello `{key}` (AUT-40 / AUT-36 CA-4)"
            ));
        }
    }
    let sealed = read_seal_from_validacion_at(repo, head_sha, persist_ref)?
        .ok_or_else(|| format!("{path}: sello incompleto"))?;
    let computed_at_tip =
        compute_diff_seal_at_head(repo, head_sha, target_branch, persist_ref)?;
    if sealed.diff_digest != computed_at_tip.diff_digest {
        return Err(format!(
            "{path}: diff_digest no coincide (sellado={}, recalculado={})",
            sealed.diff_digest, computed_at_tip.diff_digest
        ));
    }
    if sealed.validated_base_sha != computed_at_tip.validated_base_sha {
        return Err(format!(
            "{path}: validated_base_sha no coincide (sellado={}, actual={})",
            sealed.validated_base_sha, computed_at_tip.validated_base_sha
        ));
    }
    let anchor = sealed.validated_head_sha.trim();
    if anchor != head_sha {
        let mb = git_output(
            repo,
            &["merge-base", anchor, head_sha],
        )?;
        if mb != anchor {
            return Err(format!(
                "{path}: validated_head_sha {anchor} no es ancestro de HEAD {head_sha}"
            ));
        }
    }
    let tree_at_anchor = tree_sha_for_commit(repo, anchor)?;
    if sealed.validated_tree_sha != tree_at_anchor {
        return Err(format!(
            "{path}: validated_tree_sha no coincide (sellado={}, árbol en {anchor}={tree_at_anchor})",
            sealed.validated_tree_sha
        ));
    }
    Ok(())
}

/// Normaliza `persist_ref` absoluto del host a ruta lógica relativa al repo (PPR / DCC).
pub fn normalize_persist_ref_relative(repo: &Path, persist_ref: &str) -> String {
    let trimmed = persist_ref.trim();
    if Path::new(trimmed).is_absolute() {
        Path::new(trimmed)
            .strip_prefix(repo)
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .unwrap_or_else(|_| trimmed.trim_start_matches("./").to_string())
    } else {
        trimmed.trim_start_matches("./").to_string()
    }
}


/// AUT-269 / DA-2: serializar ruta para JSON/documental relativa al `repo`.
/// Si `path` coincide con `repo`, devuelve `"."`. Si el abs no está bajo `repo`,
/// no fuga el host: devuelve `None` (omitir campo).
pub fn path_for_json(repo: &Path, path: &Path) -> Option<String> {
    if !path.is_absolute() {
        let t = path.to_string_lossy().replace('\\', "/");
        let t = t.trim().trim_start_matches("./");
        return Some(if t.is_empty() {
            ".".to_string()
        } else {
            t.to_string()
        });
    }
    match path.strip_prefix(repo) {
        Ok(p) => {
            let s = p.to_string_lossy().replace('\\', "/");
            Some(if s.is_empty() {
                ".".to_string()
            } else {
                s
            })
        }
        Err(_) => None,
    }
}

/// AUT-269: relativiza un string de path ya serializado (abs→relativo; vacío→`"."`).
/// Si tras normalizar sigue absoluto (fuera del repo), devuelve `None`.
pub fn path_str_for_json(repo: &Path, raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    path_for_json(repo, Path::new(trimmed))
}

/// HEAD auditado en PPR: rama de trabajo si existe, si no `HEAD` actual.
pub fn resolve_audit_head_sha(repo: &Path, pr_branch: Option<&str>) -> Result<String, String> {
    if let Some(branch) = pr_branch {
        let refname = format!("refs/heads/{branch}");
        if let Ok(sha) = git_output(repo, &["rev-parse", "--verify", &refname]) {
            return Ok(sha);
        }
    }
    git_output(repo, &["rev-parse", "HEAD"])
}

/// Gate bloqueante AUT-190: vigencia de `diff_digest` en `{persist_ref}/validacion.md`.
pub fn verify_diff_seal_ppr_gate(
    repo: &Path,
    persist_ref: &str,
    head_sha: &str,
    target_branch: &str,
) -> Result<(), String> {
    let rel = normalize_persist_ref_relative(repo, persist_ref);
    let branch = target_branch.trim();
    let branch = branch.strip_prefix("refs/heads/").unwrap_or(branch);
    verify_diff_seal_at_head(repo, head_sha, branch, &rel)
}

/// Slug bajo raíces `PersistKind` cuyo nombre empieza por `fixture-lab-` (lab; AUT-54).
pub(crate) fn persist_ref_is_lab_fixture(persist_ref: &str) -> bool {
    match PersistRef::parse_existing(persist_ref) {
        Ok(p) => p.slug().starts_with("fixture-lab-"),
        Err(_) => false,
    }
}

/// `persist_ref` relativos bajo raíces `PersistKind` con `validacion.md` en HEAD.
pub fn list_persist_refs_with_validacion(repo: &Path, head_sha: &str) -> Result<Vec<String>, String> {
    let roots = cycle_persist::persist_kind_roots();
    let mut args: Vec<&str> = vec!["ls-tree", "-r", "--name-only", head_sha, "--"];
    args.extend(roots.iter().copied());
    let out = git_output(repo, &args)?;
    let mut refs: Vec<String> = out
        .lines()
        .filter(|l| l.ends_with("/validacion.md"))
        .filter_map(|l| {
            let base = l.trim_end_matches("/validacion.md");
            PersistRef::parse_existing(base)
                .ok()
                .map(|p| p.as_relative_path().to_string())
        })
        .collect();
    refs.sort();
    refs.dedup();
    Ok(refs)
}

fn merge_base_for_ci(
    repo: &Path,
    head_sha: &str,
    target_branch: &str,
) -> Result<String, String> {
    git_output(
        repo,
        &[
            "merge-base",
            &format!("origin/{target_branch}"),
            head_sha,
        ],
    )
    .or_else(|_| git_output(repo, &["merge-base", target_branch, head_sha]))
}

/// Raíz canónica `<PersistKind::canonical_root>/<slug>` a partir de una ruta tocada en el diff.
pub fn persist_ref_from_docs_path(path: &str) -> Option<String> {
    let p = path.trim().replace('\\', "/");
    let parts: Vec<&str> = p.split('/').filter(|x| !x.is_empty()).collect();
    if parts.len() < 3 {
        return None;
    }
    let candidate = format!("{}/{}/{}", parts[0], parts[1], parts[2]);
    PersistRef::parse_existing(&candidate)
        .ok()
        .map(|r| r.as_relative_path().to_string())
}

/// `persist_ref` con al menos un fichero bajo raíces de ciclo modificado en `base..head`.
pub fn persist_refs_touched_in_range(
    repo: &Path,
    base_sha: &str,
    head_sha: &str,
) -> Result<Vec<String>, String> {
    let roots = cycle_persist::persist_kind_roots();
    let mut args: Vec<&str> = vec!["diff", "--name-only", base_sha, head_sha, "--"];
    args.extend(roots.iter().copied());
    let out = git_output(repo, &args)?;
    let mut refs: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for line in out.lines() {
        if let Some(r) = persist_ref_from_docs_path(line) {
            refs.insert(r);
        }
    }
    Ok(refs.into_iter().collect())
}

pub fn verify_diff_seal_ci(
    repo: &Path,
    head_sha: &str,
    target_branch: &str,
) -> Result<JsonValue, String> {
    let merge_base = merge_base_for_ci(repo, head_sha, target_branch)?;
    let touched = persist_refs_touched_in_range(repo, &merge_base, head_sha)?;
    let with_validacion: std::collections::HashSet<String> =
        list_persist_refs_with_validacion(repo, head_sha)?
            .into_iter()
            .collect();
    let persist_refs: Vec<String> = touched
        .into_iter()
        .filter(|p| with_validacion.contains(p))
        .collect();
    let mut checked = Vec::new();
    let mut skipped = Vec::new();
    let mut errors = Vec::new();
    if persist_refs.is_empty() {
        return Ok(json!({
            "ok": true,
            "head_sha": head_sha,
            "target_branch": target_branch,
            "merge_base": merge_base,
            "checked": checked,
            "skipped": skipped,
            "errors": errors,
            "scope": "persist_ref tocados en merge-base..head con validacion.md"
        }));
    }
    for persist_ref in persist_refs {
        // Paridad AUT-54 / accept-pr: fixtures lab no exigen sello en barrido CI.
        if persist_ref_is_lab_fixture(&persist_ref) {
            skipped.push(persist_ref);
            continue;
        }
        match validacion_requires_ci_seal_check_at(repo, head_sha, &persist_ref) {
            Ok(true) => {
                match verify_diff_seal_at_head(repo, head_sha, target_branch, &persist_ref) {
                    Ok(()) => checked.push(persist_ref),
                    Err(e) => errors.push(json!({"persist_ref": persist_ref, "error": e})),
                }
            }
            Ok(false) => skipped.push(persist_ref),
            Err(e) => errors.push(json!({"persist_ref": persist_ref, "error": e})),
        }
    }
    let ok = errors.is_empty();
    Ok(json!({
        "ok": ok,
        "head_sha": head_sha,
        "target_branch": target_branch,
        "merge_base": merge_base,
        "checked": checked,
        "skipped": skipped,
        "errors": errors,
        "scope": "persist_ref tocados en merge-base..head con validacion.md"
    }))
}

fn resolve_branch_head_sha(repo: &Path, branch: &str) -> Result<String, String> {
    git_output(
        repo,
        &[
            "rev-parse",
            "--verify",
            &format!("refs/heads/{branch}"),
        ],
    )
    .or_else(|_| {
        git_output(
            repo,
            &["rev-parse", "--verify", &format!("origin/{branch}")],
        )
    })
}

fn lab_skip_diff_seal_accept() -> bool {
    for key in ["SDDIA_LAB_SKIP_DIFF_SEAL_ACCEPT", "SDDIA_LAB_SKIP_DIFF_SEAL"] {
        if std::env::var(key)
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on"))
            .unwrap_or(false)
        {
            return true;
        }
    }
    false
}

fn reseal_no_commit() -> bool {
    matches!(
        std::env::var("SDDIA_RESEAL_NO_COMMIT").as_deref(),
        Ok(v) if matches!(v.to_lowercase().as_str(), "1" | "true" | "yes" | "on")
    )
}

/// Gate AUT-41: bloquea merge en `accept-pr` si el sello no cubre el diff actual de la rama origen.
pub fn validate_for_accept_pr_merge(
    repo: &Path,
    source_branch: &str,
    target_branch: &str,
    persist_ref_explicit: Option<&str>,
) -> Result<(), String> {
    if lab_skip_diff_seal_accept() {
        return Ok(());
    }
    let head = resolve_branch_head_sha(repo, source_branch)?;
    let mut to_check: Vec<String> = Vec::new();
    if let Some(p) = persist_ref_explicit {
        let t = p.trim().trim_start_matches("./");
        if !t.is_empty() {
            to_check.push(t.to_string());
        }
    }
    // Con persist_ref del ciclo no se barre el árbol: un fixture APTO sin sello
    // abortaba la fusión de cualquier rama (AUT-53).
    // Sin persist_ref, el barrido queda acotado a persist_refs tocados por
    // target...source (AUT-147): un legado APTO sin sello fuera del diff no aborta.
    if to_check.is_empty() {
        let base = merge_base_for_ci(repo, &head, target_branch)?;
        let touched: std::collections::HashSet<String> =
            persist_refs_touched_in_range(repo, &base, &head)?
                .into_iter()
                .collect();
        for p in list_persist_refs_with_validacion(repo, &head)? {
            if persist_ref_is_lab_fixture(&p) {
                continue;
            }
            if !touched.contains(&p) {
                continue;
            }
            to_check.push(p);
        }
    }
    for persist in to_check {
        if !validacion_requires_ci_seal_check_at(repo, &head, &persist)? {
            continue;
        }
        verify_diff_seal_at_head(repo, &head, target_branch, &persist)?;
        apto_coherence::validate_apto_coherence(repo, &persist)
            .map_err(|f| f.to_error_string())?;
        super::parental_close_gate::assert_parental_close_allowed(
            repo,
            &persist,
            &super::parental_close_gate::ParentalCloseEvidence::success_seal(),
        )
        .map_err(|f| f.to_error_string())?;
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResealOutcome {
    /// Sin `global: APTO` ni campos de sello previos.
    SkippedNoScope,
    /// Digest ya alineado con HEAD.
    Unchanged,
    /// `validacion.md` sellado y commiteado.
    Committed {
        diff_digest: String,
        validated_head_sha: String,
    },
}

/// Correlación Presented (store ∥ fallback validacion.md) para reseal pre-push.
pub fn presented_id_for_reseal(repo: &Path, branch: &str, persist_ref: &str) -> Option<String> {
    super::tracker_pbi_meta::presented_event_id_for_branch(repo, branch).or_else(|| {
        super::tracker_pbi_meta::presented_event_id_from_validacion(repo, persist_ref)
    })
}

/// Rollback atómico del commit de reseal (AUT-178).
pub fn reset_hard_to_sha(repo: &Path, sha: &str) -> Result<(), String> {
    let status = Command::new("git")
        .args(["reset", "--hard", sha])
        .current_dir(repo)
        .status()
        .map_err(|e| format!("git reset --hard: {e}"))?;
    if !status.success() {
        return Err(format!("git reset --hard {sha} falló"));
    }
    Ok(())
}

/// AUT-42: actualiza sello en working tree y commitea (pre-push PR OPEN).
pub fn reseal_validacion_for_branch(
    repo: &Path,
    head_sha: &str,
    branch: &str,
    target_branch: &str,
    persist_ref: &str,
) -> Result<ResealOutcome, String> {
    if lab_skip_diff_seal_accept() {
        return Ok(ResealOutcome::SkippedNoScope);
    }
    if !validacion_requires_ci_seal_check_at(repo, head_sha, persist_ref)? {
        return Ok(ResealOutcome::SkippedNoScope);
    }
    validacion_ready_for_seal(repo, persist_ref)?;
    let computed = compute_diff_seal_at_head(repo, head_sha, target_branch, persist_ref)?;
    if let Some(sealed) = read_seal_from_validacion_at(repo, head_sha, persist_ref)? {
        if sealed.diff_digest == computed.diff_digest
            && sealed.validated_base_sha == computed.validated_base_sha
            && sealed.validated_head_sha == computed.validated_head_sha
        {
            return Ok(ResealOutcome::Unchanged);
        }
    }
    apply_diff_seal_to_validacion(repo, persist_ref, &computed)?;
    if reseal_no_commit() {
        return Ok(ResealOutcome::Committed {
            diff_digest: computed.diff_digest,
            validated_head_sha: head_sha.to_string(),
        });
    }
    let rel = validacion_rel(repo, persist_ref);
    let add = Command::new("git")
        .args(["add", &rel])
        .current_dir(repo)
        .status()
        .map_err(|e| format!("git add: {e}"))?;
    if !add.success() {
        return Err("git add validacion.md falló".into());
    }
    let msg = format!("pre-push: re-sello diff validacion ({branch})");
    let commit = Command::new("git")
        .args(["commit", "-m", &msg])
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git commit: {e}"))?;
    if !commit.status.success() {
        let stderr = String::from_utf8_lossy(&commit.stderr);
        if stderr.contains("nothing to commit") {
            return Ok(ResealOutcome::Unchanged);
        }
        return Err(format!("git commit re-sello: {stderr}"));
    }
    let new_head = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git rev-parse HEAD: {e}"))?;
    if !new_head.status.success() {
        return Err("git rev-parse HEAD tras re-sello falló".into());
    }
    let validated_head_sha = String::from_utf8_lossy(&new_head.stdout)
        .trim()
        .to_string();
    Ok(ResealOutcome::Committed {
        diff_digest: computed.diff_digest,
        validated_head_sha,
    })
}

pub fn validacion_ready_for_seal(repo: &Path, persist_ref: &str) -> Result<(), String> {
    let fs = cycle_persist::RepoArtifactFs::new(repo);
    let persist = cycle_persist::PersistRef::parse_existing(persist_ref.trim())
        .map_err(|e| format!("persist_ref: {e}"))?;
    let rel = validacion_rel(repo, persist_ref);
    if !fs.exists(&rel) {
        return Err("validacion.md ausente".into());
    }
    let manifest = cycle_persist::read_cycle_validacion(&fs, &persist)?;
    let global_v = manifest
        .global
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_uppercase();
    if global_v != "APTO" {
        return Err(format!("global={global_v}; se exige APTO"));
    }
    Ok(())
}

pub fn apply_diff_seal_to_validacion(
    repo: &Path,
    persist_ref: &str,
    seal: &DiffSeal,
) -> Result<PathBuf, String> {
    let rel = validacion_rel(repo, persist_ref);
    let path = repo.join(&rel);
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let patch: YamlValue = serde_yaml::from_str(&format!(
        "validated_base_sha: \"{}\"\nvalidated_head_sha: \"{}\"\nvalidated_tree_sha: \"{}\"\ndiff_digest: \"{}\"\n",
        seal.validated_base_sha,
        seal.validated_head_sha,
        seal.validated_tree_sha,
        seal.diff_digest,
    ))
    .map_err(|e| e.to_string())?;
    let sealed = seal_markdown(&raw, &patch)?;
    fs::write(&path, &sealed).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Recalcula digest excluyendo `validacion.md` del `persist_ref` y el resto bajo `docs/` (AUT-40 multi-scope).
pub fn recompute_digest_excluding_validacion(
    repo: &Path,
    base_sha: &str,
    head_sha: &str,
    persist_ref: &str,
) -> Result<String, String> {
    let exclude = validacion_rel(repo, persist_ref);
    let diff_text = git_output(
        repo,
        &[
            "-c",
            "diff.renames=false",
            "diff",
            &format!("{base_sha}..{head_sha}"),
            "--",
            ".",
            &format!(":(exclude){exclude}"),
            // Evita acoplamiento entre sellos de distintos persist_ref en el mismo PR.
            ":(exclude)docs/**/validacion.md",
        ],
    )?;
    let mut hasher = Sha256::new();
    hasher.update(diff_text.as_bytes());
    Ok(format!("sha256:{:x}", hasher.finalize()))
}

pub fn seal_patch_json(seal: &DiffSeal) -> JsonValue {
    json!({
        "validated_base_sha": seal.validated_base_sha,
        "validated_head_sha": seal.validated_head_sha,
        "validated_tree_sha": seal.validated_tree_sha,
        "diff_digest": seal.diff_digest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::cycle_persist::PersistKind;
    use std::process::Command;

    fn feat(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Feature, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn fix(slug: &str) -> String {
        PersistRef::canonical(PersistKind::Fix, slug)
            .unwrap()
            .as_relative_path()
            .to_string()
    }

    fn art(persist: &str, file: &str) -> String {
        format!("{persist}/{file}")
    }

    fn val(persist: &str) -> String {
        art(persist, "validacion.md")
    }

    #[test]
    fn digest_excludes_validacion_md_from_diff() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo)
            .status()
            .expect("init");
        for key in [("user.email", "t@t"), ("user.name", "t")] {
            Command::new("git")
                .args(["config", key.0, key.1])
                .current_dir(repo)
                .status()
                .ok();
        }
        fs::write(repo.join("code.txt"), "v1\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "base"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["checkout", "-qb", "feat/x"])
            .current_dir(repo)
            .status()
            .unwrap();
        let persist = &feat("x");
        fs::create_dir_all(repo.join(persist)).unwrap();
        fs::write(repo.join("code.txt"), "v2\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "code"])
            .current_dir(repo)
            .status()
            .unwrap();
        let base = git_output(repo, &["merge-base", "main", "HEAD"]).unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let d0 = recompute_digest_excluding_validacion(repo, &base, &head, persist).unwrap();
        fs::write(
            repo.join(val(&feat("x")).as_str()),
            "---\nglobal: APTO\n---\n\n# v\n",
        )
        .unwrap();
        let d1 = recompute_digest_excluding_validacion(repo, &base, &head, persist).unwrap();
        assert_eq!(d0, d1, "solo validacion.md no debe cambiar el digest");
    }

    #[test]
    fn aut191_recompute_digest_invariant_across_diff_renames_config() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo)
            .status()
            .expect("init");
        for key in [("user.email", "t@t"), ("user.name", "t")] {
            Command::new("git")
                .args(["config", key.0, key.1])
                .current_dir(repo)
                .status()
                .ok();
        }
        fs::write(repo.join("src_foo.rs"), "body\n").unwrap();
        Command::new("git")
            .args(["add", "src_foo.rs"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "base"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["checkout", "-qb", "feat/rename"])
            .current_dir(repo)
            .status()
            .unwrap();
        fs::create_dir_all(repo.join("src/foo")).unwrap();
        fs::write(repo.join("src/foo/mod.rs"), "body\n").unwrap();
        fs::remove_file(repo.join("src_foo.rs")).unwrap();
        Command::new("git")
            .args(["add", "-A"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "rename-like"])
            .current_dir(repo)
            .status()
            .unwrap();
        let persist = &fix("aut191");
        fs::create_dir_all(repo.join(persist)).unwrap();
        let base = git_output(repo, &["merge-base", "main", "HEAD"]).unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let mut digests = Vec::new();
        for renames in ["false", "true", "copies"] {
            Command::new("git")
                .args(["config", "diff.renames", renames])
                .current_dir(repo)
                .status()
                .unwrap();
            digests.push(
                recompute_digest_excluding_validacion(repo, &base, &head, persist).unwrap(),
            );
        }
        assert_eq!(
            digests[0], digests[1],
            "digest debe ignorar diff.renames local (true)"
        );
        assert_eq!(
            digests[0], digests[2],
            "digest debe ignorar diff.renames local (copies)"
        );
    }

    #[test]
    fn apply_seal_writes_frontmatter_fields() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo)
            .status()
            .expect("init");
        for key in [("user.email", "t@t"), ("user.name", "t")] {
            Command::new("git")
                .args(["config", key.0, key.1])
                .current_dir(repo)
                .status()
                .ok();
        }
        fs::write(repo.join("a.txt"), "1\n").unwrap();
        Command::new("git")
            .args(["add", "a.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "base"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["checkout", "-qb", "feat/y"])
            .current_dir(repo)
            .status()
            .unwrap();
        let persist = &feat("y");
        fs::create_dir_all(repo.join(persist)).unwrap();
        fs::write(
            repo.join(val(&feat("y")).as_str()),
            "---\nglobal: APTO\nbranch: feat/y\n---\n\n# ok\n",
        )
        .unwrap();
        fs::write(repo.join("a.txt"), "2\n").unwrap();
        Command::new("git")
            .args(["add", "a.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "change"])
            .current_dir(repo)
            .status()
            .unwrap();
        validacion_ready_for_seal(repo, persist).expect("ready");
        let seal = compute_diff_seal(repo, "feat/y", "main", persist).expect("seal");
        apply_diff_seal_to_validacion(repo, persist, &seal).expect("apply");
        let fm = parse_frontmatter(&repo.join(val(&feat("y")).as_str())).unwrap();
        assert_eq!(
            fm.get("diff_digest").and_then(|v| v.as_str()),
            Some(seal.diff_digest.as_str())
        );
        assert_eq!(
            fm.get("validated_head_sha").and_then(|v| v.as_str()),
            Some(seal.validated_head_sha.as_str())
        );
    }

    #[test]
    fn ci_verify_fails_when_apto_without_seal_fields() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        init_repo_main_feat(repo, "feat/z", &feat("z"));
        fs::write(
            repo.join(val(&feat("z")).as_str()),
            "---\nglobal: APTO\n---\n\n# ok\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", val(&feat("z")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "val"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let err = verify_diff_seal_at_head(repo, &head, "main", &feat("z")).unwrap_err();
        assert!(err.contains("validated_base_sha"));
    }

    #[test]
    fn ci_verify_fails_on_digest_mismatch() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        init_repo_main_feat(repo, "feat/w", &feat("w"));
        fs::write(
            repo.join(val(&feat("w")).as_str()),
            "---\nglobal: APTO\n---\n\n# ok\n",
        )
        .unwrap();
        fs::write(repo.join("code.txt"), "v2\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "change"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let seal = compute_diff_seal_at_head(repo, &head, "main", &feat("w")).unwrap();
        apply_diff_seal_to_validacion(repo, &feat("w"), &seal).unwrap();
        Command::new("git")
            .args(["add", val(&feat("w")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "seal"])
            .current_dir(repo)
            .status()
            .unwrap();
        fs::write(repo.join("code.txt"), "v3\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "drift"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head2 = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let err =
            verify_diff_seal_at_head(repo, &head2, "main", &feat("w")).unwrap_err();
        assert!(err.contains("diff_digest") || err.contains("validated_head_sha"));
    }

    #[test]
    fn ci_verify_passes_when_seal_matches() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        init_repo_main_feat(repo, "feat/v", &feat("v"));
        fs::write(
            repo.join(val(&feat("v")).as_str()),
            "---\nglobal: APTO\n---\n\n# ok\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", val(&feat("v")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "val"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let seal = compute_diff_seal_at_head(repo, &head, "main", &feat("v")).unwrap();
        apply_diff_seal_to_validacion(repo, &feat("v"), &seal).unwrap();
        Command::new("git")
            .args(["add", val(&feat("v")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "seal"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        verify_diff_seal_at_head(repo, &head, "main", &feat("v")).expect("match");
    }

    #[test]
    fn accept_pr_merge_blocks_when_seal_stale() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        init_repo_main_feat(repo, "feat/ap", &feat("ap"));
        fs::write(
            repo.join(val(&feat("ap")).as_str()),
            "---\nglobal: APTO\n---\n\n# ok\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", val(&feat("ap")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "val"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let seal = compute_diff_seal_at_head(repo, &head, "main", &feat("ap")).unwrap();
        apply_diff_seal_to_validacion(repo, &feat("ap"), &seal).unwrap();
        Command::new("git")
            .args(["add", val(&feat("ap")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "seal"])
            .current_dir(repo)
            .status()
            .unwrap();
        fs::write(repo.join("code.txt"), "drift\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "drift"])
            .current_dir(repo)
            .status()
            .unwrap();
        let err = validate_for_accept_pr_merge(repo, "feat/ap", "main", None).unwrap_err();
        assert!(err.contains("diff_digest") || err.contains("validated_head_sha"));
    }

    #[test]
    fn aut53_scoped_persist_ref_ignores_sibling_fixture_apto_without_seal() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let cycle = &fix("cycle-ap");
        init_repo_main_feat(repo, "fix/cycle", cycle);
        let fixture = &feat("fixture-lab-done-gate-lab");
        fs::create_dir_all(repo.join(fixture)).unwrap();
        fs::write(
            repo.join(fixture).join("validacion.md"),
            "---\nglobal: APTO\npbi_archived: false\n---\n\n# fixture\n",
        )
        .unwrap();
        fs::write(
            repo.join(val(&fix("cycle-ap")).as_str()),
            "---\nglobal: APTO\n---\n\n# ok\n",
        )
        .unwrap();
        fs::write(
            repo.join(art(&fix("cycle-ap"), "execution.md").as_str()),
            "---\nstatus: complete\nverdict: ok\n---\n\n# ok\n",
        )
        .unwrap();
        fs::write(
            repo.join(art(&fix("cycle-ap"), "objectives.md").as_str()),
            "---\nfeature_name: cycle-ap\n---\n\n# cycle-ap\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", "."])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "val"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let seal = compute_diff_seal_at_head(repo, &head, "main", cycle).unwrap();
        apply_diff_seal_to_validacion(repo, cycle, &seal).unwrap();
        Command::new("git")
            .args(["add", val(&fix("cycle-ap")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "seal"])
            .current_dir(repo)
            .status()
            .unwrap();
        validate_for_accept_pr_merge(repo, "fix/cycle", "main", Some(cycle.as_str()))
            .expect("hermano fixture APTO sin sello no debe abortar el ciclo");
    }

    #[test]
    fn aut53_scoped_persist_ref_still_blocks_stale_seal_on_cycle() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = &feat("ap");
        init_repo_main_feat(repo, "feat/ap", persist);
        fs::write(
            repo.join(val(&feat("ap")).as_str()),
            "---\nglobal: APTO\n---\n\n# ok\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", val(&feat("ap")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "val"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let seal = compute_diff_seal_at_head(repo, &head, "main", persist).unwrap();
        apply_diff_seal_to_validacion(repo, persist, &seal).unwrap();
        Command::new("git")
            .args(["add", val(&feat("ap")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "seal"])
            .current_dir(repo)
            .status()
            .unwrap();
        fs::write(repo.join("code.txt"), "drift\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "drift"])
            .current_dir(repo)
            .status()
            .unwrap();
        let err =
            validate_for_accept_pr_merge(repo, "feat/ap", "main", Some(persist.as_str())).unwrap_err();
        assert!(err.contains("diff_digest") || err.contains("validated_head_sha"));
    }

    #[test]
    fn aut54_legacy_sweep_skips_lab_fixture_apto_without_seal() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let fixture = &feat("fixture-lab-done-gate-lab");
        init_repo_main_feat(repo, "feat/audit", &feat("only-real"));
        fs::create_dir_all(repo.join(fixture)).unwrap();
        fs::write(
            repo.join(fixture).join("validacion.md"),
            "---\nglobal: APTO\n---\n\n# fixture\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", "."])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "fixture"])
            .current_dir(repo)
            .status()
            .unwrap();
        validate_for_accept_pr_merge(repo, "feat/audit", "main", None)
            .expect("legacy barrido no debe fallar solo por fixture fixture-lab-*");
    }

    #[test]
    fn aut54_legacy_sweep_still_checks_non_fixture_persist() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let persist = &feat("ap");
        init_repo_main_feat(repo, "feat/ap", persist);
        let fixture = &feat("fixture-lab-done-gate-lab");
        fs::create_dir_all(repo.join(fixture)).unwrap();
        fs::write(
            repo.join(fixture).join("validacion.md"),
            "---\nglobal: APTO\n---\n\n# fixture\n",
        )
        .unwrap();
        fs::write(
            repo.join(val(&feat("ap")).as_str()),
            "---\nglobal: APTO\n---\n\n# ok\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", "."])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "val"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let seal = compute_diff_seal_at_head(repo, &head, "main", persist).unwrap();
        apply_diff_seal_to_validacion(repo, persist, &seal).unwrap();
        Command::new("git")
            .args(["add", val(&feat("ap")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "seal"])
            .current_dir(repo)
            .status()
            .unwrap();
        fs::write(repo.join("code.txt"), "drift\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "drift"])
            .current_dir(repo)
            .status()
            .unwrap();
        let err = validate_for_accept_pr_merge(repo, "feat/ap", "main", None).unwrap_err();
        assert!(
            !err.contains("fixture-lab-"),
            "error must not blame fixture: {err}"
        );
        assert!(err.contains("diff_digest") || err.contains("validated_head_sha"));
    }

    #[test]
    fn persist_ref_is_lab_fixture_detects_slug() {
        assert!(persist_ref_is_lab_fixture(
            &feat("fixture-lab-done-gate-lab")
        ));
        assert!(!persist_ref_is_lab_fixture(&feat("real-fix")));
    }

    /// AUT-328 / CI `verify-diff-digest`: fixtures `fixture-lab-*` sin sello → `skipped`, no `errors`.
    #[test]
    fn aut328_verify_diff_seal_ci_skips_lab_fixture_without_seal() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let real = &feat("ci-real-persist");
        init_repo_main_feat(repo, "feat/ci", real);
        for slug in [
            "fixture-lab-done-gate-lab",
            "fixture-lab-done-gate-lab-both",
            "fixture-lab-done-gate-lab-review",
        ] {
            let fixture = feat(slug);
            fs::create_dir_all(repo.join(&fixture)).unwrap();
            fs::write(
                repo.join(&fixture).join("validacion.md"),
                "---\nglobal: APTO\n---\n\n# fixture\n",
            )
            .unwrap();
        }
        fs::write(
            repo.join(val(real).as_str()),
            "---\nglobal: APTO\n---\n\n# real sin sello\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", "."])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "touch fixtures and real"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let report = verify_diff_seal_ci(repo, &head, "main").expect("report");
        let skipped: Vec<String> = report
            .get("skipped")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let errors = report
            .get("errors")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        assert_eq!(errors, 1, "solo el persist real sin sello debe fallar");
        for slug in [
            "fixture-lab-done-gate-lab",
            "fixture-lab-done-gate-lab-both",
            "fixture-lab-done-gate-lab-review",
        ] {
            let p = feat(slug);
            assert!(
                skipped.iter().any(|s| s == &p),
                "fixture {p} debe estar en skipped, got {skipped:?}"
            );
        }
        let err0 = report["errors"][0]["error"]
            .as_str()
            .unwrap_or("");
        assert!(
            err0.contains(real),
            "error debe citar persist real: {err0}"
        );
        assert!(
            !err0.contains("fixture-lab-"),
            "error no debe citar fixture: {err0}"
        );
    }


    #[test]
    fn aut178_reseal_commits_when_presented_absent_without_resealed_event() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        init_repo_main_feat(repo, "feat/r-absent", &feat("r-absent"));
        fs::write(
            repo.join(val(&feat("r-absent")).as_str()),
            "---\nglobal: APTO\n---\n\n# ok\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", val(&feat("r-absent")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "val"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let mut seal = compute_diff_seal_at_head(repo, &head, "main", &feat("r-absent")).unwrap();
        seal.diff_digest = "sha256:deadbeef".into();
        apply_diff_seal_to_validacion(repo, &feat("r-absent"), &seal).unwrap();
        Command::new("git")
            .args(["add", val(&feat("r-absent")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "stale-seal"])
            .current_dir(repo)
            .status()
            .unwrap();
        fs::write(repo.join("code.txt"), "drift\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "drift"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head_before = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        match reseal_validacion_for_branch(
            repo,
            &head_before,
            "feat/r-absent",
            "main",
            &feat("r-absent"),
        )
        .expect("reseal")
        {
            ResealOutcome::Committed { .. } => {}
            other => panic!("expected Committed seal without Presented, got {other:?}"),
        }
        let head_after = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        assert_ne!(
            head_before, head_after,
            "sello debe commitearse aunque falte Presented"
        );
        let sealed = read_seal_from_validacion_at(repo, &head_after, &feat("r-absent"))
            .expect("read seal")
            .expect("seal fields");
        let computed =
            compute_diff_seal_at_head(repo, &head_after, "main", &feat("r-absent")).unwrap();
        assert_eq!(sealed.diff_digest, computed.diff_digest);
    }

    #[test]
    fn aut178_reseal_with_presented_commits_when_digest_drifts() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        init_repo_main_feat(repo, "feat/r-ok", &feat("r-ok"));
        fs::write(
            repo.join(val(&feat("r-ok")).as_str()),
            "---\nglobal: APTO\npr_presented_event_id: 11111111-1111-4111-8111-111111111111\n---\n\n# ok\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", val(&feat("r-ok")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "val"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let mut seal = compute_diff_seal_at_head(repo, &head, "main", &feat("r-ok")).unwrap();
        seal.diff_digest = "sha256:deadbeef".into();
        apply_diff_seal_to_validacion(repo, &feat("r-ok"), &seal).unwrap();
        Command::new("git")
            .args(["add", val(&feat("r-ok")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "stale-seal"])
            .current_dir(repo)
            .status()
            .unwrap();
        fs::write(repo.join("code.txt"), "drift\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "drift"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head2 = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        match reseal_validacion_for_branch(repo, &head2, "feat/r-ok", "main", &feat("r-ok"))
            .expect("reseal")
        {
            ResealOutcome::Committed { .. } => {}
            other => panic!("expected Committed with Presented present, got {other:?}"),
        }
    }

    #[test]
    fn aut178_reset_hard_restores_sha() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        init_repo_main_feat(repo, "feat/r-rb", &feat("r-rb"));
        let before = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        fs::write(repo.join("code.txt"), "x\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "ghost"])
            .current_dir(repo)
            .status()
            .unwrap();
        assert_ne!(before, git_output(repo, &["rev-parse", "HEAD"]).unwrap());
        reset_hard_to_sha(repo, &before).expect("reset");
        assert_eq!(before, git_output(repo, &["rev-parse", "HEAD"]).unwrap());
    }

    #[test]
    fn reseal_commits_when_digest_changes() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        init_repo_main_feat(repo, "feat/r", &feat("r"));
        fs::write(
            repo.join(val(&feat("r")).as_str()),
            "---\nglobal: APTO\npr_presented_event_id: 11111111-1111-4111-8111-111111111111\n---\n\n# ok\n",
        )
        .unwrap();
        Command::new("git")
            .args(["add", val(&feat("r")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "val"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        let seal = compute_diff_seal_at_head(repo, &head, "main", &feat("r")).unwrap();
        apply_diff_seal_to_validacion(repo, &feat("r"), &seal).unwrap();
        Command::new("git")
            .args(["add", val(&feat("r")).as_str()])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "seal"])
            .current_dir(repo)
            .status()
            .unwrap();
        fs::write(repo.join("code.txt"), "drift\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "drift"])
            .current_dir(repo)
            .status()
            .unwrap();
        let head2 = git_output(repo, &["rev-parse", "HEAD"]).unwrap();
        match reseal_validacion_for_branch(repo, &head2, "feat/r", "main", &feat("r"))
            .expect("reseal")
        {
            ResealOutcome::Committed { .. } => {}
            other => panic!("expected committed, got {other:?}"),
        }
        let fm = parse_frontmatter(&repo.join(val(&feat("r")).as_str())).unwrap();
        assert!(fm.get("diff_digest").and_then(|v| v.as_str()).is_some());
    }

    fn init_repo_main_feat(repo: &Path, branch: &str, persist: &str) {
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo)
            .status()
            .expect("init");
        for key in [("user.email", "t@t"), ("user.name", "t")] {
            Command::new("git")
                .args(["config", key.0, key.1])
                .current_dir(repo)
                .status()
                .ok();
        }
        fs::create_dir_all(repo.join(persist)).unwrap();
        fs::write(repo.join("code.txt"), "v1\n").unwrap();
        Command::new("git")
            .args(["add", "."])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "base"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["checkout", "-qb", branch])
            .current_dir(repo)
            .status()
            .unwrap();
    }

    #[test]
    fn aut147_unscoped_sweep_ignores_legacy_apto_outside_diff() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(repo)
            .status()
            .expect("init");
        for key in [("user.email", "t@t"), ("user.name", "t")] {
            Command::new("git")
                .args(["config", key.0, key.1])
                .current_dir(repo)
                .status()
                .ok();
        }
        fs::create_dir_all(repo.join(&feat("legacy"))).unwrap();
        fs::write(
            repo.join(val(&feat("legacy")).as_str()),
            "---\nglobal: APTO\n---\n\n# legado sin sello\n",
        )
        .unwrap();
        fs::write(repo.join("code.txt"), "v1\n").unwrap();
        Command::new("git")
            .args(["add", "."])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "base"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["branch", "-M", "main"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["checkout", "-qb", "feat/ap"])
            .current_dir(repo)
            .status()
            .unwrap();
        fs::write(repo.join("code.txt"), "v2\n").unwrap();
        Command::new("git")
            .args(["add", "code.txt"])
            .current_dir(repo)
            .status()
            .unwrap();
        Command::new("git")
            .args(["commit", "-qm", "code"])
            .current_dir(repo)
            .status()
            .unwrap();
        validate_for_accept_pr_merge(repo, "feat/ap", "main", None)
            .expect("legado APTO sin sello fuera del diff no debe bloquear");
    }

    #[test]
    fn persist_ref_from_docs_path_extracts_slug() {
        assert_eq!(
            persist_ref_from_docs_path(&art(&fix("foo"), "spec.md")).as_deref(),
            Some(fix("foo").as_str())
        );
        assert!(persist_ref_from_docs_path("SddIA/x.rs").is_none());
    }
}
