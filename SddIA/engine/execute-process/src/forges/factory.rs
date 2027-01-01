//! Forjas por `entity_class` (paridad `execute_process_forges.py` + skill/event en capsules).

use super::common::{
    append_row, apply_implementation_source_git_apply, apply_markdown_body_replacements,
    capability_name, dependencies_from_inputs,
    apply_entity_uuid_migrate, format_dependencies_yaml, handoff_create, idempotent_forge_handoff,
    index_archivo_md_match, merge_migration_handoff,
    optional_str, parse_frontmatter, patch_action_content_update, merge_daemon_capabilities,
    patch_daemon_declaration,
    patch_artifact_body_replacements, patch_artifact_yaml_replacements,
    patch_hash_signature_refresh, patch_norm_content_update,
    patch_process_outputs_update, patch_process_phases_update, refresh_process_hash, repo_tool_base,
    required_str, resolve_lifecycle_operation, sha256_canon, sha256_text,
    sanitize_action_index_description, str_field, sync_action_index_row, sync_daemons_index_census,
    sync_event_family_class_count, sync_events_root_family_count, update_library_norm_index_version,
    update_process_index_version,
    norm_integrity_hash, generate_uuid, with_paths_rollback,
};
use crate::core::paths::load_paths_config;
use crate::core::resolver::{process_search_roots, resolve_event_contract, resolve_process_path};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};

/// Fallback alineado a `domain_authority::SOFTWARE_PROCESS_MEMBERSHIP` (evita ciclo forges↔engine).
const SOFTWARE_PROCESS_MEMBERSHIP_FALLBACK: &[&str] = &[
    "feature",
    "bug-fix",
    "refactorization",
    "pull-request-review",
    "accept-pr",
    "delivery-close-cycle",
];

fn process_in_software_membership(repo: &Path, name: &str) -> bool {
    let path = repo.join("SddIA/library/codexes/codex-software-engineering.md");
    if path.is_file() {
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Some((fm, _)) = split_md_frontmatter(&raw) {
                if let Ok(v) = serde_yaml::from_str::<Value>(&fm) {
                    if let Some(arr) = v.get("process_membership").and_then(|x| x.as_array()) {
                        return arr.iter().any(|x| x.as_str() == Some(name));
                    }
                }
            }
        }
    }
    SOFTWARE_PROCESS_MEMBERSHIP_FALLBACK.contains(&name)
}

fn split_md_frontmatter(raw: &str) -> Option<(String, String)> {
    let mut lines = raw.lines();
    if lines.next()? != "---" {
        return None;
    }
    let mut fm = String::new();
    for line in lines.by_ref() {
        if line == "---" {
            let body: String = lines.collect::<Vec<_>>().join("\n");
            return Some((fm, body));
        }
        fm.push_str(line);
        fm.push('\n');
    }
    None
}

const TRINITY_FAMILIES: &[&str] = &["telemetry", "orchestration", "domain"];

fn resolve_effective_event_family(inputs: &Value) -> Result<String, String> {
    let raw = inputs
        .get("event_family")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "event_family requerido (telemetry | orchestration | domain)".to_string())?;
    let effective = raw.to_lowercase();
    if TRINITY_FAMILIES.contains(&effective.as_str()) {
        Ok(effective)
    } else {
        Err(format!(
            "event_family inválido: {raw:?}; debe ser telemetry, orchestration o domain"
        ))
    }
}

fn event_family_subscriptions_note(family: &str, event_type: &str) -> String {
    let rel = match family {
        "domain" => "event-domain-subscriptions.json",
        "telemetry" => "event-telemetry-subscriptions.json",
        "orchestration" => "event-orchestration-subscriptions.json",
        _ => "event-subscriptions.json",
    };
    format!("Ver `SddIA/core/{rel}` → clave `{event_type}`.")
}

#[doc(hidden)]
pub fn resolve_meta_contract_path(
    repo: &Path,
    preferred_subdir: Option<&str>,
    name: &str,
) -> Option<PathBuf> {
    if !name.ends_with("-contract")
        || name.contains('/')
        || name.contains('\\')
        || name.contains("..")
    {
        return None;
    }
    let sddia = repo.join("SddIA");
    if let Some(sub) = preferred_subdir {
        let p = sddia.join(sub).join(format!("{name}.md"));
        if p.is_file() {
            return Some(p);
        }
    }
    let Ok(rd) = fs::read_dir(&sddia) else {
        return None;
    };
    let mut dirs: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    for dir in dirs {
        let candidate = dir.join(format!("{name}.md"));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    // AUT-223: meta-contracts anidados vía cumulo.paths.json → contracts.* (basename match).
    let expected = format!("{name}.md");
    if let Ok(cfg) = load_paths_config(repo) {
        if let Some(contracts) = cfg.get("contracts").and_then(|v| v.as_object()) {
            let mut hits: Vec<PathBuf> = contracts
                .values()
                .filter_map(|v| v.as_str())
                .filter(|rel| {
                    Path::new(rel)
                        .file_name()
                        .and_then(|f| f.to_str())
                        == Some(expected.as_str())
                })
                .map(|rel| repo.join(rel))
                .filter(|p| p.is_file())
                .collect();
            hits.sort();
            if let Some(p) = hits.into_iter().next() {
                return Some(p);
            }
        }
    }
    None
}

#[doc(hidden)]
pub fn update_meta_contract_artifact(
    repo: &Path,
    preferred_subdir: Option<&str>,
    name: &str,
    inputs: &Value,
    legacy_version_key: Option<&str>,
) -> Result<Value, String> {
    let contract_path = resolve_meta_contract_path(repo, preferred_subdir, name)
        .ok_or_else(|| {
            format!("meta-contract no encontrado: SddIA/*/{name}.md ni contracts.* en cumulo.paths.json")
        })?;
    let text = fs::read_to_string(&contract_path).map_err(|e| e.to_string())?;
    let old_hash = sha256_text(&text);

    let hash_refresh = inputs
        .get("hash_refresh_only")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let replacements = inputs.get("markdown_body_replacements");
    let has_replacements = replacements
        .and_then(|v| v.as_array())
        .map(|a| !a.is_empty())
        .unwrap_or(false);
    let explicit_version = optional_str(inputs, "contract_version")
        .or_else(|| legacy_version_key.and_then(|k| optional_str(inputs, k)));

    if !hash_refresh && !has_replacements && explicit_version.is_none() {
        return Err(format!(
            "meta-contract update sin campo de mutación reconocido para {name} (requiere markdown_body_replacements o hash_refresh_only)"
        ));
    }

    let (yaml, body) = split_md_frontmatter(&text).unwrap_or((String::new(), text.clone()));
    let new_body = if let Some(rep) = replacements.filter(|_| has_replacements) {
        apply_markdown_body_replacements(&body, rep)?
    } else {
        body
    };
    let new_yaml = if let Some(ref ver) = explicit_version {
        if yaml.contains("contract_version:") {
            upsert_yaml_line(&yaml, "contract_version", ver)
        } else {
            yaml
        }
    } else {
        yaml
    };
    let joined = if new_yaml.is_empty() {
        new_body
    } else {
        format!("---\n{new_yaml}---\n{new_body}")
    };
    fs::write(&contract_path, &joined).map_err(|e| e.to_string())?;
    let new_hash = sha256_text(&joined);

    let version = explicit_version.unwrap_or_else(|| {
        new_yaml
            .lines()
            .find_map(|l| l.trim().strip_prefix("contract_version:"))
            .map(|v| v.trim().trim_matches('"').trim_matches('\'').to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "1.0.0".to_string())
    });
    let rel = relpath_under_repo(repo, &contract_path);
    let mut out = json!({
        "artifact_contract_md": rel,
        "handoff_entity_uuid": name,
        "handoff_hash_signature_old": old_hash,
        "handoff_hash_signature_new": new_hash,
        "handoff_version": version,
        "skip_domain_seal": true,
    });
    if name == "agents-contract" {
        out["artifact_agent_md"] = json!(rel);
    } else if name == "events-contract" {
        out["artifact_event_md"] = json!(rel);
    }
    Ok(out)
}

pub fn run_tool_forge(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let name = optional_name(inputs, "tool_name")?;
    let lifecycle = resolve_lifecycle_operation(inputs, "create");
    if lifecycle == "update" && name.ends_with("-contract") {
        return update_meta_contract_artifact(repo, Some("tools"), &name, inputs, Some("tools_contract_version"));
    }
    let scope = str_field(inputs, "scope", "core");
    let base = repo_tool_base(repo, &scope);
    let tool_path = base.join(format!("{name}.md"));

    if lifecycle == "update" {
        if !tool_path.is_file() {
            return Err(format!("tool update: no existe {}", tool_path.display()));
        }
        apply_implementation_source_git_apply(repo, inputs)?;
        if inputs
            .get("hash_refresh_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            let patch = patch_hash_signature_refresh(&tool_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        if let Some(replacements) = inputs.get("markdown_body_replacements") {
            let (entity_uuid, old_hash, new_hash, version) =
                patch_artifact_body_replacements(&tool_path, replacements)?;
            return Ok(json!({
                "handoff_entity_uuid": entity_uuid,
                "handoff_hash_signature_new": new_hash,
                "handoff_hash_signature_old": old_hash,
                "handoff_version": version,
            }));
        }
        if inputs.get("implementation_source_git_apply").is_some() {
            let patch = patch_hash_signature_refresh(&tool_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        return Err(format!(
            "tool update sin parche reconocido; no se regenera {}",
            tool_path.display()
        ));
    }

    if let Some(skip) = idempotent_forge_handoff(&tool_path, &lifecycle)? {
        return Ok(skip);
    }

    let context = str_field(inputs, "tool_context", "ecosystem-evolution");
    let version = str_field(inputs, "tool_version", "1.0.0");
    let contract_ver = str_field(inputs, "tools_contract_version", "1.2.0");
    let domain_origin = str_field(inputs, "domain_origin", "SddIA");
    let desc = inputs
        .get("execution_logic")
        .and_then(|v| v.as_str())
        .unwrap_or(&format!("Tool {name}"))
        .to_string();
    let tool_uuid = generate_uuid(repo)?;
    let cap = capability_name(&name);
    let hash_sig = sha256_canon(
        repo,
        &json!({"tool_name": name, "tool_context": context, "scope": scope}),
    )?;

    let body = format!(
        r#"---
uuid: "{tool_uuid}"
name: "{name}"
version: "{version}"
contract: "tools-contract v{contract_ver}"
domain_origin: "{domain_origin}"
context: "{context}"
capabilities:
  - "{cap}"
hash_signature: "{hash_sig}"
implementation_path_ref: "SddIA/tools/{name}"
---

# {name}

{desc}
"#
    );
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    fs::write(&tool_path, body).map_err(|e| e.to_string())?;
    let row = format!(
        "| `{name}.md` | `{tool_uuid}` | {name} | {version} | tools-contract v{contract_ver} | {context} | `{cap}` |"
    );
    append_row(&base.join("index.md"), &row, &name)?;
    Ok(handoff_create(
        &tool_uuid,
        &hash_sig,
        &version,
        json!({
            "origin_topology": if scope == "local" { "local" } else { "core" },
        }),
    ))
}

pub fn run_action_forge(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let name = optional_name(inputs, "action_name")?;
    let lifecycle = resolve_lifecycle_operation(inputs, "create");
    if lifecycle == "update" && name.ends_with("-contract") {
        return update_meta_contract_artifact(repo, Some("actions"), &name, inputs, Some("actions_contract_version"));
    }
    let action_path = repo.join("SddIA/actions").join(format!("{name}.md"));

    if lifecycle == "update" {
        if !action_path.is_file() {
            return Err(format!("action update: no existe {}", action_path.display()));
        }
        if inputs
            .get("hash_refresh_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            let patch = patch_hash_signature_refresh(&action_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        let pre_existing_uuid_not_v4 = crate::engine::entity_no_anemia::validate_entity_file(
            repo,
            &action_path,
            "action",
        )
        .iter()
        .any(|v| v.code == "UUID_NOT_V4");
        let pre_existing_uuid_invalid = crate::engine::entity_no_anemia::validate_entity_file(
            repo,
            &action_path,
            "action",
        )
        .iter()
        .any(|v| v.code == "UUID_INVALID");
        let action_index = repo.join("SddIA/actions/index.md");
        let (patch, warnings, migration_meta) = with_paths_rollback(
            &[&action_path, &action_index],
            || {
            if let Some(replacements) = inputs.get("artifact_yaml_replacements") {
                patch_artifact_yaml_replacements(&action_path, replacements)?;
            }
            let patch = patch_action_content_update(repo, &action_path, inputs)?;
            let migration_meta = apply_entity_uuid_migrate(
                repo,
                inputs,
                &action_index,
                1,
                &name,
                &action_path,
            )?;
            // UUID legacy heredado: tolerancia solo si ya existía o si hay migración explícita.
            let (warnings, blockers): (Vec<_>, Vec<_>) =
                crate::engine::entity_no_anemia::validate_entity_file(repo, &action_path, "action")
                    .into_iter()
                    .partition(|v| {
                        (v.code == "UUID_NOT_V4" && pre_existing_uuid_not_v4)
                            || (v.code == "UUID_INVALID" && pre_existing_uuid_invalid)
                            || (migration_meta.is_some()
                                && matches!(v.code.as_str(), "UUID_NOT_V4" | "UUID_INVALID"))
                    });
            if !blockers.is_empty() {
                return Err(format!(
                    "action update anti-anemia: {}",
                    blockers
                        .iter()
                        .map(|v| format!("{}:{}", v.code, v.detail))
                        .collect::<Vec<_>>()
                        .join("; ")
                ));
            }
            let description = inputs
                .get("action_body")
                .or_else(|| inputs.get("orchestration_logic"))
                .and_then(|v| v.as_str())
                .and_then(sanitize_action_index_description);
            sync_action_index_row(
                &action_index,
                &name,
                &patch.new_version,
                &patch.context,
                description.as_deref(),
                &patch.capabilities,
            )?;
            Ok((patch, warnings, migration_meta))
        },
        )?;
        let handoff_uuid = migration_meta
            .as_ref()
            .and_then(|m| m.get("entity_uuid_new").and_then(|v| v.as_str()))
            .unwrap_or(&patch.entity_uuid);
        let mut out = json!({
            "handoff_entity_uuid": handoff_uuid,
            "handoff_hash_signature_new": patch.new_hash,
            "handoff_hash_signature_old": patch.old_hash,
            "handoff_version": patch.new_version,
            "anemia_warnings": warnings,
        });
        if let Some(m) = migration_meta {
            out["entity_uuid_migration"] = m;
        }
        return Ok(out);
    }

    if let Some(skip) = idempotent_forge_handoff(&action_path, &lifecycle)? {
        return Ok(skip);
    }

    let context = str_field(inputs, "action_context", "ecosystem-evolution");
    let version = str_field(inputs, "action_version", "1.0.0");
    let contract_ver = str_field(inputs, "actions_contract_version", "1.2.0");
    let orchestration = inputs
        .get("orchestration_logic")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            "action create: orchestration_logic requerido con secciones ## contractuales (propósito + orquestación/límites)"
                .to_string()
        })?;
    let index_blurb = sanitize_action_index_description(orchestration)
        .ok_or("action create: orchestration_logic sin prosa para la descripción del índice")?;
    let action_uuid = generate_uuid(repo)?;
    let cap = capability_name(&name);
    let hash_sig = sha256_canon(repo, &json!({"action_name": name, "action_context": context}))?;

    let body = format!(
        r#"---
uuid: "{action_uuid}"
name: "{name}"
version: "{version}"
contract: "actions-contract v{contract_ver}"
context: "{context}"
capabilities:
  - "{cap}"
hash_signature: "{hash_sig}"
---

# Acción: {name}

{orchestration}
"#
    );
    fs::create_dir_all(action_path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&action_path, body).map_err(|e| e.to_string())?;
    let viols = crate::engine::entity_no_anemia::validate_entity_file(repo, &action_path, "action");
    if !viols.is_empty() {
        let _ = fs::remove_file(&action_path);
        return Err(format!(
            "action forge anti-anemia: {}",
            viols
                .iter()
                .map(|v| format!("{}:{}", v.code, v.detail))
                .collect::<Vec<_>>()
                .join("; ")
        ));
    }
    let row = format!(
        "| {name} | `{action_uuid}` | {version} | {context} | {index_blurb} | `{cap}` |"
    );
    append_row(&repo.join("SddIA/actions/index.md"), &row, &name)?;
    Ok(handoff_create(&action_uuid, &hash_sig, &version, json!({})))
}

/// Destino de escritura process (L-JURIS-MEMBERSHIP-PLUS-FLAG + process_domain_roots).
struct ProcessWriteDest {
    root_abs: PathBuf,
    root_rel: String,
    jurisdiction: String,
}

fn relpath_under_repo(repo: &Path, abs: &Path) -> String {
    abs.strip_prefix(repo)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| abs.display().to_string().replace('\\', "/"))
}

fn cfg_process_core_rel(cfg: &Value) -> String {
    cfg.get("directories")
        .and_then(|d| d.get("process"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "SddIA/process".to_string())
}

fn cfg_process_domain_rels(cfg: &Value) -> Vec<String> {
    cfg.get("directories")
        .and_then(|d| d.get("process_domain_roots"))
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .map(|s| s.trim().trim_end_matches('/').replace('\\', "/"))
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn classify_process_jurisdiction(repo: &Path, inputs: &Value, name: &str) -> Result<String, String> {
    match inputs
        .get("process_jurisdiction")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some("domain") => Ok("domain".into()),
        Some("core") => Ok("core".into()),
        Some(other) => Err(format!(
            "process_jurisdiction inválido: {other:?}; debe ser domain | core"
        )),
        None => {
            if process_in_software_membership(repo, name) {
                Ok("domain".into())
            } else {
                Ok("core".into())
            }
        }
    }
}

fn resolve_process_write_dest(
    repo: &Path,
    inputs: &Value,
    name: &str,
) -> Result<ProcessWriteDest, String> {
    let cfg = load_paths_config(repo).unwrap_or_else(|_| {
        json!({
            "directories": {
                "process": "SddIA/process",
                "process_domain_roots": []
            }
        })
    });
    let core_rel = cfg_process_core_rel(&cfg);
    let domain_rels = cfg_process_domain_rels(&cfg);
    let jurisdiction = classify_process_jurisdiction(repo, inputs, name)?;

    if jurisdiction == "core" {
        return Ok(ProcessWriteDest {
            root_abs: repo.join(&core_rel),
            root_rel: core_rel,
            jurisdiction,
        });
    }

    if domain_rels.is_empty() {
        return Err(
            "process_jurisdiction=domain pero directories.process_domain_roots vacío (Cúmulo/overlay)"
                .into(),
        );
    }

    let chosen = if let Some(explicit) = inputs
        .get("process_domain_root")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let explicit = explicit.trim_end_matches('/').replace('\\', "/");
        if !domain_rels.iter().any(|r| r == &explicit) {
            return Err(format!(
                "process_domain_root {explicit:?} no ∈ directories.process_domain_roots fusionado"
            ));
        }
        explicit
    } else {
        domain_rels[0].clone()
    };

    Ok(ProcessWriteDest {
        root_abs: repo.join(&chosen),
        root_rel: chosen,
        jurisdiction,
    })
}

/// L-UNIQ-MULTI: colisión name/aliases en unión Core ∪ process_domain_roots.
fn find_process_identity_collision(
    repo: &Path,
    name: &str,
    extra_aliases: &[String],
) -> Result<Option<PathBuf>, String> {
    let roots = match process_search_roots(repo) {
        Ok(r) => r,
        Err(_) => vec![repo.join("SddIA/process")],
    };
    let mut needles: Vec<&str> = vec![name];
    for a in extra_aliases {
        needles.push(a.as_str());
    }

    for root in roots {
        if !root.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&root).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
            if stem == "index" || stem == "process-contract" {
                continue;
            }
            if needles.contains(&stem) {
                return Ok(Some(path));
            }
            let fm = parse_frontmatter(&path)?;
            if let Some(n) = fm.get("name").and_then(|v| v.as_str()) {
                if needles.contains(&n) {
                    return Ok(Some(path));
                }
            }
            if let Some(aliases) = fm.get("aliases").and_then(|v| v.as_array()) {
                for a in aliases {
                    if let Some(as_) = a.as_str() {
                        if needles.contains(&as_) {
                            return Ok(Some(path));
                        }
                    }
                }
            }
        }
    }
    Ok(None)
}

fn process_aliases_from_inputs(inputs: &Value) -> Vec<String> {
    inputs
        .get("process_aliases")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

fn locate_existing_process_path(repo: &Path, name: &str) -> Option<PathBuf> {
    resolve_process_path(repo, name).ok().or_else(|| {
        let legacy = repo.join("SddIA/process").join(format!("{name}.md"));
        legacy.is_file().then_some(legacy)
    })
}

fn forge_outputs_extra(dest: &ProcessWriteDest, name: &str) -> Value {
    json!({
        "resolved_process_root": dest.root_rel,
        "process_jurisdiction_applied": dest.jurisdiction,
        "artifact_process_md": format!("{}/{name}.md", dest.root_rel),
        "artifact_process_index": format!("{}/index.md", dest.root_rel),
    })
}

pub fn run_process_forge(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let name = optional_name(inputs, "process_name")?;
    let lifecycle = resolve_lifecycle_operation(inputs, "create");
    if lifecycle == "update" && name.ends_with("-contract") {
        return update_meta_contract_artifact(repo, Some("process"), &name, inputs, Some("process_contract_version"));
    }

    if lifecycle == "update" {
        let Some(process_path) = locate_existing_process_path(repo, &name) else {
            return Err(format!("process update: no existe {name}"));
        };
        {
            let dest_root = process_path
                .parent()
                .ok_or_else(|| "process path sin parent".to_string())?
                .to_path_buf();
            let root_rel = relpath_under_repo(repo, &dest_root);
            let core_rel = load_paths_config(repo)
                .map(|c| cfg_process_core_rel(&c))
                .unwrap_or_else(|_| "SddIA/process".into());
            let jurisdiction = if root_rel == core_rel {
                "core"
            } else {
                "domain"
            };
            let dest = ProcessWriteDest {
                root_abs: dest_root.clone(),
                root_rel: root_rel.clone(),
                jurisdiction: jurisdiction.into(),
            };
            let process_index = dest_root.join("index.md");
            let migrate_only = optional_str(inputs, "entity_uuid_migrate").is_some()
                && inputs.get("artifact_yaml_replacements").is_none()
                && inputs.get("markdown_body_replacements").is_none()
                && inputs.get("process_phases").is_none()
                && inputs.get("process_outputs").is_none()
                && inputs.get("outputs").is_none()
                && inputs
                    .get("hash_refresh_only")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
                    == false;
            if migrate_only {
                return with_paths_rollback(&[&process_path, &process_index], || {
                    let migration_meta = apply_entity_uuid_migrate(
                        repo,
                        inputs,
                        &process_index,
                        1,
                        &name,
                        &process_path,
                    )?;
                    let fm = parse_frontmatter(&process_path)?;
                    let (old_hash, new_hash) = refresh_process_hash(&process_path)?;
                    let version = fm
                        .get("version")
                        .and_then(|v| v.as_str())
                        .unwrap_or("1.0.0")
                        .to_string();
                    let entity_uuid = fm
                        .get("uuid")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let mut out = json!({
                        "handoff_entity_uuid": entity_uuid,
                        "handoff_hash_signature_new": new_hash,
                        "handoff_hash_signature_old": old_hash,
                        "handoff_version": version,
                    });
                    merge_migration_handoff(&mut out, &migration_meta);
                    if let (Value::Object(base), Value::Object(ext)) =
                        (&mut out, forge_outputs_extra(&dest, &name))
                    {
                        for (k, v) in ext {
                            base.insert(k, v);
                        }
                    }
                    Ok(out)
                });
            }
            let yaml_only = inputs.get("artifact_yaml_replacements").is_some()
                && inputs.get("markdown_body_replacements").is_none()
                && inputs.get("process_phases").is_none()
                && inputs.get("process_outputs").is_none()
                && inputs.get("outputs").is_none();
            if yaml_only {
                return with_paths_rollback(&[&process_path, &process_index], || {
                    patch_artifact_yaml_replacements(
                        &process_path,
                        &inputs["artifact_yaml_replacements"],
                    )?;
                    let migration_meta = apply_entity_uuid_migrate(
                        repo,
                        inputs,
                        &process_index,
                        1,
                        &name,
                        &process_path,
                    )?;
                    let fm = parse_frontmatter(&process_path)?;
                    let (old_hash, new_hash) = refresh_process_hash(&process_path)?;
                    let version = fm
                        .get("version")
                        .and_then(|v| v.as_str())
                        .unwrap_or("1.0.0")
                        .to_string();
                    let entity_uuid = fm
                        .get("uuid")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let mut out = json!({
                        "handoff_entity_uuid": entity_uuid,
                        "handoff_hash_signature_new": new_hash,
                        "handoff_hash_signature_old": old_hash,
                        "handoff_version": version,
                    });
                    merge_migration_handoff(&mut out, &migration_meta);
                    if let (Value::Object(base), Value::Object(ext)) =
                        (&mut out, forge_outputs_extra(&dest, &name))
                    {
                        for (k, v) in ext {
                            base.insert(k, v);
                        }
                    }
                    Ok(out)
                });
            }
            if let Some(replacements) = inputs.get("artifact_yaml_replacements") {
                patch_artifact_yaml_replacements(&process_path, replacements)?;
            }
            if let Some(replacements) = inputs.get("markdown_body_replacements") {
                let (entity_uuid, body_old_hash, _, version) =
                    patch_artifact_body_replacements(&process_path, replacements)?;
                let (phase_old_hash, new_hash) = refresh_process_hash(&process_path)?;
                let old_hash = phase_old_hash.unwrap_or(body_old_hash);
                let mut out = json!({
                    "handoff_entity_uuid": entity_uuid,
                    "handoff_hash_signature_new": new_hash,
                    "handoff_hash_signature_old": old_hash,
                    "handoff_version": version,
                });
                if let (Value::Object(base), Value::Object(ext)) =
                    (&mut out, forge_outputs_extra(&dest, &name))
                {
                    for (k, v) in ext {
                        base.insert(k, v);
                    }
                }
                return Ok(out);
            }
            let phases_opt = inputs.get("process_phases").filter(|p| {
                p.as_array().map(|a| !a.is_empty()).unwrap_or(false)
            });
            if let Some(phases) = phases_opt {
                let explicit_ver = optional_str(inputs, "process_version");
                let inputs_patch = inputs
                    .get("process_inputs")
                    .or_else(|| inputs.get("inputs"));
                let workspace_template = optional_str(inputs, "workspace_template");
                let patch = patch_process_phases_update(
                    &process_path,
                    phases,
                    explicit_ver.as_deref(),
                    inputs_patch,
                    workspace_template.as_deref(),
                    inputs.get("process_context"),
                )?;
                if patch.old_version != patch.new_version {
                    update_process_index_version(
                        &dest_root.join("index.md"),
                        &name,
                        &patch.new_version,
                    )?;
                }
                let mut out = json!({
                    "handoff_entity_uuid": patch.entity_uuid,
                    "handoff_hash_signature_new": patch.new_hash,
                    "handoff_hash_signature_old": patch.old_hash,
                    "handoff_version": patch.new_version,
                });
                if let (Value::Object(base), Value::Object(ext)) =
                    (&mut out, forge_outputs_extra(&dest, &name))
                {
                    for (k, v) in ext {
                        base.insert(k, v);
                    }
                }
                return Ok(out);
            }
            let outputs_only = inputs
                .get("process_outputs")
                .or_else(|| inputs.get("outputs"))
                .filter(|o| {
                    o.as_array()
                        .map(|a| !a.is_empty())
                        .unwrap_or(false)
                });
            if let Some(outs) = outputs_only {
                let explicit_ver = optional_str(inputs, "process_version");
                let patch = patch_process_outputs_update(
                    &process_path,
                    outs,
                    explicit_ver.as_deref(),
                )?;
                if patch.old_version != patch.new_version {
                    update_process_index_version(
                        &dest_root.join("index.md"),
                        &name,
                        &patch.new_version,
                    )?;
                }
                let mut out = json!({
                    "handoff_entity_uuid": patch.entity_uuid,
                    "handoff_hash_signature_new": patch.new_hash,
                    "handoff_hash_signature_old": patch.old_hash,
                    "handoff_version": patch.new_version,
                });
                if let (Value::Object(base), Value::Object(ext)) =
                    (&mut out, forge_outputs_extra(&dest, &name))
                {
                    for (k, v) in ext {
                        base.insert(k, v);
                    }
                }
                return Ok(out);
            }

            if inputs
                .get("hash_refresh_only")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
            {
                let fm = parse_frontmatter(&process_path)?;
                let (old_hash, new_hash) = refresh_process_hash(&process_path)?;
                let version = fm
                    .get("version")
                    .and_then(|v| v.as_str())
                    .unwrap_or("1.0.0")
                    .to_string();
                let mut out = json!({
                    "handoff_entity_uuid": fm.get("uuid"),
                    "handoff_hash_signature_new": new_hash,
                    "handoff_hash_signature_old": old_hash,
                    "handoff_version": version,
                });
                if let (Value::Object(base), Value::Object(ext)) =
                    (&mut out, forge_outputs_extra(&dest, &name))
                {
                    for (k, v) in ext {
                        base.insert(k, v);
                    }
                }
                return Ok(out);
            }

            return Err(format!(
                "process update sin campo de mutación reconocido para {name}; no se regenera {}",
                process_path.display()
            ));
        }
    }

    let dest = resolve_process_write_dest(repo, inputs, &name)?;
    let process_path = dest.root_abs.join(format!("{name}.md"));
    let aliases = process_aliases_from_inputs(inputs);

    if lifecycle == "create" {
        if let Some(hit) = find_process_identity_collision(repo, &name, &aliases)? {
            if hit != process_path {
                return Err(format!(
                    "L-UNIQ-MULTI: identidad {name:?} colisiona con {}",
                    relpath_under_repo(repo, &hit)
                ));
            }
        }
    }

    if let Some(skip) = idempotent_forge_handoff(&process_path, &lifecycle)? {
        let mut out = skip;
        if let (Value::Object(base), Value::Object(ext)) =
            (&mut out, forge_outputs_extra(&dest, &name))
        {
            for (k, v) in ext {
                base.insert(k, v);
            }
        }
        return Ok(out);
    }

    let context_val = match inputs.get("process_context") {
        Some(v @ Value::Array(a)) if !a.is_empty() => v.clone(),
        Some(Value::String(s)) if !s.trim().is_empty() => json!(s.trim()),
        _ => json!("ecosystem-evolution"),
    };
    let context_cell = match &context_val {
        Value::Array(arr) => arr
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        Value::String(s) => s.clone(),
        _ => "ecosystem-evolution".into(),
    };
    let version = str_field(inputs, "process_version", "1.0.0");
    let contract_ver = str_field(inputs, "process_contract_version", "1.3.0");
    let desc = str_field(inputs, "process_description", &format!("Proceso {name}"));
    let phases = inputs
        .get("process_phases")
        .cloned()
        .filter(|p| p.as_array().map(|a| !a.is_empty()).unwrap_or(false))
        .unwrap_or_else(|| json!([{"name": "Fase inicial", "intent": desc}]));
    let process_uuid = generate_uuid(repo)?;
    let workspace_template = str_field(
        inputs,
        "workspace_template",
        ".SddIA/workspaces/{process_name}/{execution_id}/",
    );

    let mut fm = serde_json::Map::new();
    fm.insert("uuid".into(), json!(process_uuid));
    fm.insert("name".into(), json!(name));
    fm.insert("version".into(), json!(version));
    fm.insert(
        "contract".into(),
        json!(format!("process-contract v{contract_ver}")),
    );
    fm.insert("workspace_template".into(), json!(workspace_template));
    fm.insert("context".into(), context_val);
    fm.insert("hash_signature".into(), json!("sha256:pending"));
    if !aliases.is_empty() {
        fm.insert("aliases".into(), json!(aliases));
    }
    if let Some(ins) = inputs
        .get("process_inputs")
        .or_else(|| inputs.get("inputs"))
        .cloned()
        .filter(|v| !v.is_null())
    {
        fm.insert("inputs".into(), ins);
    }
    if let Some(outs) = inputs
        .get("process_outputs")
        .or_else(|| inputs.get("outputs"))
        .cloned()
        .filter(|v| !v.is_null())
    {
        fm.insert("outputs".into(), outs);
    }
    fm.insert("phases".into(), phases.clone());
    if let Some(inv) = inputs
        .get("process_phase_invocations")
        .or_else(|| inputs.get("phase_invocations"))
        .cloned()
        .filter(|v| !v.is_null())
    {
        fm.insert("phase_invocations".into(), inv);
    }

    let yaml_out = serde_yaml::to_string(&Value::Object(fm)).map_err(|e| e.to_string())?;
    let yaml_out = yaml_out
        .strip_prefix("---\n")
        .unwrap_or(&yaml_out)
        .trim_end()
        .to_string();
    let body = format!("---\n{yaml_out}\n---\n\n# {name}\n\n{desc}\n");
    fs::create_dir_all(&dest.root_abs).map_err(|e| e.to_string())?;
    fs::write(&process_path, &body).map_err(|e| e.to_string())?;
    let written = parse_frontmatter(&process_path)?;
    let written_phases = written.get("phases").cloned().unwrap_or(Value::Null);
    if written_phases != phases {
        let _ = fs::remove_file(&process_path);
        return Err(
            "materialización incompleta: phases escritas ≠ process_phases (EV-AUD-003)".into(),
        );
    }
    let (_hash_old, hash_sig) = match refresh_process_hash(&process_path) {
        Ok(h) => h,
        Err(e) => {
            let _ = fs::remove_file(&process_path);
            return Err(e);
        }
    };
    let summary: String = desc.chars().take(60).collect();
    let aliases_cell = if aliases.is_empty() {
        "—".to_string()
    } else {
        aliases.join(", ")
    };
    let row = format!(
        "| {name} | {process_uuid} | {version} | {context_cell} | {aliases_cell} | {summary} |"
    );
    if let Err(e) = append_row(&dest.root_abs.join("index.md"), &row, &name) {
        let _ = fs::remove_file(&process_path);
        return Err(e);
    }
    Ok(handoff_create(
        &process_uuid,
        &hash_sig,
        &version,
        forge_outputs_extra(&dest, &name),
    ))
}

fn upsert_yaml_line(yaml: &str, key: &str, value: &str) -> String {
    let line = format!("{key}: \"{value}\"");
    if yaml.contains(&format!("{key}:")) {
        let re = regex::Regex::new(&format!(r"(?m)^{key}:\s*.+$")).expect("re");
        re.replace(yaml, line).to_string()
    } else if yaml.ends_with('\n') {
        format!("{yaml}{line}\n")
    } else {
        format!("{yaml}\n{line}\n")
    }
}

fn append_table_cell(line: &str, cell: &str) -> String {
    let trimmed = line.trim_end().trim_end_matches('|').trim_end();
    format!("{trimmed} | {cell} |")
}

fn refresh_agent_hash_line_delimited(path: &Path) -> Result<super::common::HashRefreshResult, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    if !text.contains("hash_signature:") {
        let (yaml, body) = split_md_frontmatter(&text).ok_or("frontmatter ausente")?;
        let yaml = yaml.trim_end_matches('\n');
        let joined = format!("---\n{yaml}\nhash_signature: \"sha256:pending\"\n---\n{body}");
        fs::write(path, joined).map_err(|e| e.to_string())?;
    }
    patch_hash_signature_refresh(path)
}

fn upsert_cognitive_role_index(index_path: &Path, name: &str, descriptor: &str) -> Result<(), String> {
    let text = fs::read_to_string(index_path).map_err(|e| e.to_string())?;
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let header_at = lines
        .iter()
        .position(|l| l.contains("| Archivo fuente |") && l.contains("Allowed policies"))
        .ok_or("cabecera de catálogo ausente")?;
    if !lines[header_at].contains("Cognitive role") {
        lines[header_at] = append_table_cell(&lines[header_at], "Cognitive role");
        if header_at + 1 < lines.len() && lines[header_at + 1].contains("---") {
            lines[header_at + 1] = append_table_cell(&lines[header_at + 1], "----------------");
        }
    }
    let marker = format!("| `{name}.md` |");
    let row_at = lines
        .iter()
        .position(|l| l.contains(&marker))
        .ok_or_else(|| format!("fila de catálogo ausente: {name}"))?;
    if !lines[row_at].contains(descriptor) {
        lines[row_at] = append_table_cell(&lines[row_at], descriptor);
    }
    let mut out = lines.join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    fs::write(index_path, out).map_err(|e| e.to_string())
}

pub fn run_agent_forge(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let name = optional_name(inputs, "agent_name")?;
    let lifecycle = resolve_lifecycle_operation(inputs, "create");
    if lifecycle == "update" && name.ends_with("-contract") {
        return update_meta_contract_artifact(repo, Some("agents"), &name, inputs, Some("agents_contract_version"));
    }
    let agent_path = repo.join("SddIA/agents").join(format!("{name}.md"));
    if let Some(skip) = idempotent_forge_handoff(&agent_path, &lifecycle)? {
        return Ok(skip);
    }
    if lifecycle == "update" {
        if !agent_path.is_file() {
            return Err(format!("agent update: no existe {}", agent_path.display()));
        }
        if inputs
            .get("hash_refresh_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            let patch = refresh_agent_hash_line_delimited(&agent_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        let descriptor = inputs
            .get("cognitive_role_descriptor")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let yaml_replacements = inputs.get("artifact_yaml_replacements");
        let body_replacements = inputs.get("markdown_body_replacements");
        let has_migrate = optional_str(inputs, "entity_uuid_migrate").is_some();
        if descriptor.is_none()
            && yaml_replacements.is_none()
            && body_replacements.is_none()
            && !has_migrate
        {
            return Err(
                "agent update requiere markdown_body_replacements, artifact_yaml_replacements, cognitive_role_descriptor o entity_uuid_migrate"
                    .into(),
            );
        }
        let index_path = repo.join("SddIA/agents/index.md");
        let index_match = index_archivo_md_match(&name);
        return with_paths_rollback(&[&agent_path, &index_path], || {
            if let Some(descriptor) = descriptor {
                let text = fs::read_to_string(&agent_path).map_err(|e| e.to_string())?;
                let (yaml, body) =
                    split_md_frontmatter(&text).ok_or("frontmatter ausente en agente")?;
                let new_yaml = upsert_yaml_line(&yaml, "cognitive_role_descriptor", descriptor);
                fs::write(&agent_path, format!("---\n{new_yaml}---\n{body}"))
                    .map_err(|e| e.to_string())?;
                upsert_cognitive_role_index(&index_path, &name, descriptor)?;
            }
            if let Some(replacements) = yaml_replacements {
                patch_artifact_yaml_replacements(&agent_path, replacements)?;
            }
            let migration_meta = apply_entity_uuid_migrate(
                repo,
                inputs,
                &index_path,
                1,
                &index_match,
                &agent_path,
            )?;
            if let Some(replacements) = body_replacements {
                let (entity_uuid, old_hash, new_hash, version) =
                    patch_artifact_body_replacements(&agent_path, replacements)?;
                let mut out = json!({
                    "handoff_entity_uuid": entity_uuid,
                    "handoff_hash_signature_new": new_hash,
                    "handoff_hash_signature_old": old_hash,
                    "handoff_version": version,
                });
                merge_migration_handoff(&mut out, &migration_meta);
                return Ok(out);
            }
            let patch = refresh_agent_hash_line_delimited(&agent_path)?;
            let mut out = json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            });
            merge_migration_handoff(&mut out, &migration_meta);
            Ok(out)
        });
    }

    let policies = inputs
        .get("allowed_policies")
        .cloned()
        .unwrap_or_else(|| json!(["ecosystem-evolution"]));
    let version = str_field(inputs, "agent_version", "1.0.0");
    let contract_ver = str_field(inputs, "agents_contract_version", "1.0.0");
    let purpose = str_field(inputs, "agent_purpose", &format!("Agente {name}"));
    let agent_uuid = generate_uuid(repo)?;
    let hash_sig = sha256_canon(
        repo,
        &json!({"agent_name": name, "allowed_policies": policies}),
    )?;
    let pol_list: Vec<String> = policies
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| format!("`{s}`")))
                .collect()
        })
        .unwrap_or_default();
    let pol_str = pol_list.join(", ");
    let pol_yaml: String = policies
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| format!("  - \"{s}\"")))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_else(|| "  - \"ecosystem-evolution\"".into());

    let body = format!(
        r#"---
uuid: "{agent_uuid}"
name: "{name}"
version: "{version}"
contract: "agents-contract v{contract_ver}"
allowed_policies:
{pol_yaml}
hash_signature: "{hash_sig}"
---

# Agente: {name}

{purpose}
"#
    );
    fs::create_dir_all(agent_path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&agent_path, body).map_err(|e| e.to_string())?;
    let row = format!(
        "| `{name}.md` | `{agent_uuid}` | {name} | {version} | agents-contract v{contract_ver} | {pol_str} |"
    );
    append_row(&repo.join("SddIA/agents/index.md"), &row, &name)?;
    Ok(handoff_create(&agent_uuid, &hash_sig, &version, json!({})))
}

pub fn run_norm_forge(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let name = optional_name(inputs, "tactical_norm_name")?;
    let lifecycle = resolve_lifecycle_operation(inputs, "create");
    if lifecycle == "update" && name.ends_with("-contract") {
        return update_meta_contract_artifact(repo, Some("norms"), &name, inputs, Some("norms_contract_version"));
    }
    let library_path = repo.join("SddIA/library/norms").join(format!("{name}.md"));
    let operational_path = repo.join("SddIA/norms").join(format!("{name}.md"));
    let norm_path = if library_path.is_file() {
        library_path
    } else {
        operational_path
    };

    if lifecycle == "update" {
        if !norm_path.is_file() {
            return Err(format!("norm update: no existe {}", norm_path.display()));
        }
        apply_implementation_source_git_apply(repo, inputs)?;
        if inputs
            .get("hash_refresh_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            let patch = patch_hash_signature_refresh(&norm_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        if inputs.get("implementation_source_git_apply").is_some()
            && inputs.get("artifact_yaml_replacements").is_none()
            && inputs.get("artifact_body_replacements").is_none()
            && inputs.get("artifact_full_replacements").is_none()
        {
            let patch = patch_hash_signature_refresh(&norm_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        let patch = patch_norm_content_update(&norm_path, inputs)?;
        if patch.old_version != patch.new_version {
            update_library_norm_index_version(
                &repo.join("SddIA/library/norms/index.md"),
                &name,
                &patch.new_version,
            )?;
            update_library_norm_index_version(
                &repo.join("SddIA/norms/index.md"),
                &name,
                &patch.new_version,
            )?;
        }
        return Ok(json!({
            "handoff_entity_uuid": patch.entity_uuid,
            "handoff_hash_signature_new": patch.new_hash,
            "handoff_hash_signature_old": patch.old_hash,
            "handoff_version": patch.new_version,
        }));
    }

    if let Some(skip) = idempotent_forge_handoff(&norm_path, &lifecycle)? {
        return Ok(skip);
    }

    let version = str_field(inputs, "tactical_norm_version", "1.0.0");
    let friction = str_field(inputs, "tactical_norm_friction", &format!("Norma {name}"));
    let hard_constraints =
        str_field(inputs, "tactical_norm_hard_constraints", "Ninguna.");
    let author = str_field(inputs, "tactical_norm_author", "laboratorio");
    let scope = str_field(inputs, "norm_scope", "agnostic");
    let category = str_field(inputs, "norm_category", "workflow");
    let deps = dependencies_from_inputs(inputs);
    let dependencies_yaml = format_dependencies_yaml(&deps);
    let norm_uuid = generate_uuid(repo)?;
    let hash_sig = norm_integrity_hash(&name, &friction, &hard_constraints, &scope, &deps);

    let body = format!(
        r#"---
uuid: "{norm_uuid}"
name: "{name}"
version: "{version}"
nature: "tactical-norm"
author: "{author}"
scope: "{scope}"
category: "{category}"
{dependencies_yaml}hash_signature: "{hash_sig}"
---

## Directriz Core

{friction}

## Restricciones Duras (Aduana de Fricción)

{hard_constraints}
"#
    );
    fs::create_dir_all(norm_path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&norm_path, body).map_err(|e| e.to_string())?;
    let row = format!("| `{name}.md` | `{norm_uuid}` | {name} | {version} | {scope} | {category} |");
    append_row(&repo.join("SddIA/library/norms/index.md"), &row, &name)?;
    Ok(handoff_create(&norm_uuid, &hash_sig, &version, json!({})))
}

pub fn run_codex_forge(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let slug = optional_name(inputs, "domain_codex_slug")?;
    let lifecycle = resolve_lifecycle_operation(inputs, "create");
    if lifecycle == "update" && slug.ends_with("-contract") {
        return update_meta_contract_artifact(repo, None, &slug, inputs, Some("codex_contract_version"));
    }
    let codex_path = repo.join("SddIA/library/codexes").join(format!("{slug}.md"));
    if lifecycle == "update" {
        if !codex_path.is_file() {
            return Err(format!("codex update: no existe {}", codex_path.display()));
        }
        let replacements = inputs
            .get("markdown_body_replacements")
            .ok_or("codex update requiere markdown_body_replacements")?;
        let original = fs::read_to_string(&codex_path).map_err(|e| e.to_string())?;
        let patched = apply_markdown_body_replacements(&original, replacements)?;
        fs::write(&codex_path, patched).map_err(|e| e.to_string())?;
        if let Some(ver) = optional_str(inputs, "domain_codex_version") {
            let text = fs::read_to_string(&codex_path).map_err(|e| e.to_string())?;
            static RE_VER: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
            let re = RE_VER.get_or_init(|| regex::Regex::new(r"(?m)^version:\s*.+$").expect("re"));
            let next = re.replace(&text, format!("version: \"{ver}\"")).to_string();
            fs::write(&codex_path, next).map_err(|e| e.to_string())?;
        }
        let fm_before = parse_frontmatter(&codex_path)?;
        let old_hash = fm_before
            .get("hash_signature")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let refresh = patch_hash_signature_refresh(&codex_path)?;
        let text = fs::read_to_string(&codex_path).map_err(|e| e.to_string())?;
        static RE_CANON: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
        let re_c = RE_CANON
            .get_or_init(|| regex::Regex::new(r#"(?m)^(\s*canonical_hash:\s*).+$"#).expect("re"));
        let synced = re_c
            .replace(&text, format!("${{1}}\"{}\"", refresh.new_hash))
            .to_string();
        if synced != text {
            fs::write(&codex_path, synced).map_err(|e| e.to_string())?;
        }
        let idx = repo.join("SddIA/library/codexes/index.md");
        if let Some(ver) = optional_str(inputs, "domain_codex_version") {
            if idx.is_file() {
                let mut idx_body = fs::read_to_string(&idx).map_err(|e| e.to_string())?;
                let needle = format!("`{slug}.md`");
                if let Some(line) = idx_body.lines().find(|l| l.contains(&needle)) {
                    let cols: Vec<&str> = line.split('|').collect();
                    if cols.len() > 5 {
                        let mut new_cols: Vec<String> =
                            cols.iter().map(|c| (*c).to_string()).collect();
                        new_cols[4] = format!(" {ver} ");
                        let new_line = new_cols.join("|");
                        idx_body = idx_body.replacen(line, &new_line, 1);
                        fs::write(&idx, idx_body).map_err(|e| e.to_string())?;
                    }
                }
            }
        }
        return Ok(json!({
            "handoff_entity_uuid": refresh.entity_uuid,
            "handoff_hash_signature_new": refresh.new_hash,
            "handoff_hash_signature_old": old_hash,
            "handoff_version": refresh.version,
            "artifact_codex_md": format!("SddIA/library/codexes/{slug}.md"),
        }));
    }
    if let Some(skip) = idempotent_forge_handoff(&codex_path, &lifecycle)? {
        return Ok(skip);
    }

    let cname = str_field(inputs, "domain_codex_name", &slug);
    let version = str_field(inputs, "domain_codex_version", "1.0.0");
    let author = str_field(inputs, "domain_codex_author", "laboratorio");
    let envs = inputs
        .get("target_environment")
        .cloned()
        .unwrap_or_else(|| json!(["dev"]));
    let grade = str_field(inputs, "domain_codex_certification_grade", "Pendiente");
    let codex_uuid = generate_uuid(repo)?;
    let env_str = envs
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_else(|| "dev".into());
    let env_yaml: String = envs
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(|s| format!("  - \"{s}\"")))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_else(|| "  - \"dev\"".into());
    let hash_sig = sha256_canon(
        repo,
        &json!({"domain_codex_slug": slug, "target_environment": envs}),
    )?;

    let body = format!(
        r#"---
uuid: "{codex_uuid}"
name: "{cname}"
version: "{version}"
author: "{author}"
certification_grade: "{grade}"
target_environment:
{env_yaml}
hash_signature: "{hash_sig}"
---

# Códice: {cname}

Estrategia de dominio para {env_str}.
"#
    );
    fs::create_dir_all(codex_path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&codex_path, body).map_err(|e| e.to_string())?;
    let row = format!(
        "| `{slug}.md` | `{codex_uuid}` | {cname} | {version} | {env_str} | {grade} |"
    );
    append_row(&repo.join("SddIA/library/codexes/index.md"), &row, &slug)?;
    Ok(handoff_create(&codex_uuid, &hash_sig, &version, json!({})))
}

pub fn run_suite_forge(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let name = optional_name(inputs, "suite_name")?;
    let lifecycle = resolve_lifecycle_operation(inputs, "create");
    if lifecycle == "update" && name.ends_with("-contract") {
        return update_meta_contract_artifact(repo, Some("suites"), &name, inputs, Some("suites_contract_version"));
    }
    let suite_path = repo.join("SddIA/suites").join(format!("{name}.md"));
    if lifecycle == "update" {
        if !suite_path.is_file() {
            return Err(format!("suite update: no existe {}", suite_path.display()));
        }
        if inputs
            .get("hash_refresh_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            let patch = patch_hash_signature_refresh(&suite_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        let yaml_replacements = inputs.get("artifact_yaml_replacements");
        let body_replacements = inputs.get("markdown_body_replacements");
        let suite_index = repo.join("SddIA/suites/index.md");
        let index_match = index_archivo_md_match(&name);
        let has_migrate = optional_str(inputs, "entity_uuid_migrate").is_some();
        if has_migrate || yaml_replacements.is_some() || body_replacements.is_some() {
            return with_paths_rollback(&[&suite_path, &suite_index], || {
                if let Some(replacements) = yaml_replacements {
                    patch_artifact_yaml_replacements(&suite_path, replacements)?;
                }
                let migration_meta = apply_entity_uuid_migrate(
                    repo,
                    inputs,
                    &suite_index,
                    1,
                    &index_match,
                    &suite_path,
                )?;
                if let Some(replacements) = body_replacements {
                    let (entity_uuid, old_hash, new_hash, version) =
                        patch_artifact_body_replacements(&suite_path, replacements)?;
                    let mut out = json!({
                        "handoff_entity_uuid": entity_uuid,
                        "handoff_hash_signature_new": new_hash,
                        "handoff_hash_signature_old": old_hash,
                        "handoff_version": version,
                    });
                    merge_migration_handoff(&mut out, &migration_meta);
                    return Ok(out);
                }
                let patch = patch_hash_signature_refresh(&suite_path)?;
                let mut out = json!({
                    "handoff_entity_uuid": patch.entity_uuid,
                    "handoff_hash_signature_new": patch.new_hash,
                    "handoff_hash_signature_old": patch.old_hash,
                    "handoff_version": patch.version,
                });
                merge_migration_handoff(&mut out, &migration_meta);
                Ok(out)
            });
        }
        return Err(format!(
            "suite update sin campo de mutación reconocido para {name}; no se regenera {}",
            suite_path.display()
        ));
    }
    if let Some(skip) = idempotent_forge_handoff(&suite_path, &lifecycle)? {
        return Ok(skip);
    }

    let strategy = str_field(inputs, "execution_strategy", "run_all");
    if strategy != "fail_fast" && strategy != "run_all" {
        return Err("execution_strategy debe ser fail_fast o run_all".into());
    }
    let atomic_nodes = inputs
        .get("atomic_nodes")
        .and_then(|v| v.as_array())
        .filter(|a| !a.is_empty())
        .ok_or_else(|| "atomic_nodes no vacío requerido".to_string())?;

    let context = str_field(inputs, "suite_context", "chaos-engineering");
    let version = str_field(inputs, "suite_version", "1.0.0");
    let contract_ver = str_field(inputs, "suites_contract_version", "1.0.0");
    let suite_uuid = generate_uuid(repo)?;
    let hash_sig = sha256_canon(
        repo,
        &json!({
            "atomic_nodes": atomic_nodes,
            "execution_strategy": strategy,
            "version": version,
        }),
    )?;

    let nodes_yaml: String = atomic_nodes
        .iter()
        .filter_map(|n| {
            let obj = n.as_object()?;
            let pn = obj.get("process_name")?.as_str()?;
            let exit = obj
                .get("expected_exit_code")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            let timeout = obj.get("timeout_ms").and_then(|v| v.as_i64()).unwrap_or(120000);
            Some(format!(
                "- process_name: {pn}\n  expected_exit_code: {exit}\n  timeout_ms: {timeout}"
            ))
        })
        .collect::<Vec<_>>()
        .join("\n");

    let ctx_yaml = format!("- {context}");

    let body = format!(
        r#"---
uuid: "{suite_uuid}"
name: {name}
version: "{version}"
contract: suites-contract v{contract_ver}
context:
{ctx_yaml}
hash_signature: {hash_sig}
execution_strategy: {strategy}
atomic_nodes:
{nodes_yaml}
---

# {name}

Suite forjada por suite-creator (laboratorio SddIA).
"#
    );
    fs::create_dir_all(suite_path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&suite_path, body).map_err(|e| e.to_string())?;
    let node_count = atomic_nodes
        .iter()
        .filter(|n| n.get("process_name").and_then(|v| v.as_str()).is_some())
        .count();
    let row = format!(
        "| `{name}.md` | `{suite_uuid}` | {name} | {version} | {strategy} | {node_count} | Suite forjada ({name}). |"
    );
    append_row(&repo.join("SddIA/suites/index.md"), &row, &name)?;
    Ok(handoff_create(&suite_uuid, &hash_sig, &version, json!({})))
}

pub fn run_skill_forge(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let name = optional_name(inputs, "skill_name")?;
    let lifecycle = resolve_lifecycle_operation(inputs, "create");
    if lifecycle == "update" && name.ends_with("-contract") {
        return update_meta_contract_artifact(repo, Some("skills"), &name, inputs, Some("skills_contract_version"));
    }
    let skill_path = repo.join("SddIA/skills").join(format!("{name}.md"));
    if lifecycle == "update" {
        if !skill_path.is_file() {
            return Err(format!("skill update: no existe {}", skill_path.display()));
        }
        apply_implementation_source_git_apply(repo, inputs)?;
        if inputs
            .get("hash_refresh_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            let patch = patch_hash_signature_refresh(&skill_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        let skill_index = repo.join("SddIA/skills/index.md");
        let index_match = index_archivo_md_match(&name);
        let has_migrate = optional_str(inputs, "entity_uuid_migrate").is_some();
        if has_migrate
            && inputs.get("artifact_yaml_replacements").is_none()
            && inputs.get("markdown_body_replacements").is_none()
            && inputs.get("implementation_source_git_apply").is_none()
        {
            return with_paths_rollback(&[&skill_path, &skill_index], || {
                let migration_meta = apply_entity_uuid_migrate(
                    repo,
                    inputs,
                    &skill_index,
                    1,
                    &index_match,
                    &skill_path,
                )?;
                let patch = patch_hash_signature_refresh(&skill_path)?;
                let mut out = json!({
                    "handoff_entity_uuid": patch.entity_uuid,
                    "handoff_hash_signature_new": patch.new_hash,
                    "handoff_hash_signature_old": patch.old_hash,
                    "handoff_version": patch.version,
                });
                merge_migration_handoff(&mut out, &migration_meta);
                Ok(out)
            });
        }
        if let Some(replacements) = inputs.get("artifact_yaml_replacements") {
            return with_paths_rollback(&[&skill_path, &skill_index], || {
                let text = fs::read_to_string(&skill_path).map_err(|e| e.to_string())?;
                let (yaml, body) = split_md_frontmatter(&text).ok_or("frontmatter ausente")?;
                let new_yaml = apply_markdown_body_replacements(&yaml, replacements)?;
                fs::write(&skill_path, format!("---\n{new_yaml}---\n{body}"))
                    .map_err(|e| e.to_string())?;
                let migration_meta = apply_entity_uuid_migrate(
                    repo,
                    inputs,
                    &skill_index,
                    1,
                    &index_match,
                    &skill_path,
                )?;
                let patch = patch_hash_signature_refresh(&skill_path)?;
                let mut out = json!({
                    "handoff_entity_uuid": patch.entity_uuid,
                    "handoff_hash_signature_new": patch.new_hash,
                    "handoff_hash_signature_old": patch.old_hash,
                    "handoff_version": patch.version,
                });
                merge_migration_handoff(&mut out, &migration_meta);
                Ok(out)
            });
        }
        if let Some(replacements) = inputs.get("markdown_body_replacements") {
            return with_paths_rollback(&[&skill_path, &skill_index], || {
                let (entity_uuid, old_hash, new_hash, version) =
                    patch_artifact_body_replacements(&skill_path, replacements)?;
                let migration_meta = apply_entity_uuid_migrate(
                    repo,
                    inputs,
                    &skill_index,
                    1,
                    &index_match,
                    &skill_path,
                )?;
                let mut out = json!({
                    "handoff_entity_uuid": entity_uuid,
                    "handoff_hash_signature_new": new_hash,
                    "handoff_hash_signature_old": old_hash,
                    "handoff_version": version,
                });
                merge_migration_handoff(&mut out, &migration_meta);
                Ok(out)
            });
        }
        if inputs.get("implementation_source_git_apply").is_some() {
            let patch = patch_hash_signature_refresh(&skill_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        return Err(format!(
            "skill update sin parche reconocido; no se regenera {}",
            skill_path.display()
        ));
    }
    if lifecycle == "create" && skill_path.is_file() {
        return Err(format!("Ya existe {}", skill_path.display()));
    }

    let context = str_field(inputs, "skill_context", "ecosystem-evolution");
    let version = str_field(inputs, "skill_version", "1.0.0");
    let contract_ver = str_field(inputs, "skills_contract_version", "1.1.0");
    let desc = str_field(inputs, "skill_description", &format!("Skill {name}"));
    let in_schema = inputs
        .get("skill_inputs_schema")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let out_schema = inputs
        .get("skill_outputs_schema")
        .cloned()
        .unwrap_or_else(|| json!([]));

    let skill_uuid = generate_uuid(repo)?;
    let hash_sig = sha256_canon(
        repo,
        &json!({
            "skill_context": context,
            "skill_inputs_schema": in_schema,
            "skill_name": name,
            "skill_outputs_schema": out_schema,
            "skill_version": version,
        }),
    )?;
    let cap = capability_name(&name);

    let body = format!(
        r#"---
uuid: "{skill_uuid}"
name: "{name}"
version: "{version}"
contract: "skills-contract v{contract_ver}"
context: "{context}"
capabilities:
  - "{cap}"
hash_signature: "{hash_sig}"
inputs:
  - "inputs_placeholder": "definir segun skill_inputs_schema en forja completa"
outputs:
  - "success": "boolean"
---

# Skill: {name}

{desc}
"#
    );
    fs::create_dir_all(skill_path.parent().unwrap()).map_err(|e| e.to_string())?;
    fs::write(&skill_path, body).map_err(|e| e.to_string())?;

    let index_path = repo.join("SddIA/skills/index.md");
    let row = format!(
        "| `{name}.md` | `{skill_uuid}` | {name} | {version} | skills-contract v{contract_ver} | {context} | `{cap}` |"
    );
    if index_path.is_file() {
        let mut idx = fs::read_to_string(&index_path).map_err(|e| e.to_string())?;
        if !idx.contains(&name) {
            let marker = "| `shell-executor.md` |";
            if idx.contains(marker) {
                idx = idx.replacen(marker, &(row.clone() + "\n" + marker), 1);
            } else if !idx.contains(&name) {
                idx = format!("{}\n{row}\n", idx.trim_end());
            }
            fs::write(&index_path, idx).map_err(|e| e.to_string())?;
        }
    }

    Ok(json!({
        "artifact_skill_md": skill_path.strip_prefix(repo).unwrap_or(&skill_path).to_string_lossy().replace('\\', "/"),
        "artifact_skills_index": "SddIA/skills/index.md",
        "handoff_entity_uuid": skill_uuid,
        "handoff_hash_signature_new": hash_sig,
        "handoff_hash_signature_old": null,
        "handoff_version": version,
    }))
}

fn resolve_event_artifact_path(
    repo: &Path,
    name: &str,
    effective_family: &str,
) -> (PathBuf, PathBuf) {
    if let Ok(found) = resolve_event_contract(repo, name) {
        let events_root = found
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| repo.join("SddIA/events").join(effective_family));
        return (events_root, found);
    }
    let events_root = repo.join("SddIA/events").join(effective_family);
    let event_path = events_root.join(format!("{name}.md"));
    (events_root, event_path)
}

pub fn run_event_forge(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let name = optional_name(inputs, "event_name")?;
    let lifecycle = resolve_lifecycle_operation(inputs, "create");
    if lifecycle == "update" && name.ends_with("-contract") {
        return update_meta_contract_artifact(repo, Some("events"), &name, inputs, Some("events_contract_version"));
    }
    let effective_family = resolve_effective_event_family(inputs)?;
    let (events_root, event_path) = resolve_event_artifact_path(repo, &name, &effective_family);
    if lifecycle == "update" {
        if !event_path.is_file() {
            return Err(format!("update: no existe {}", event_path.display()));
        }
        apply_implementation_source_git_apply(repo, inputs)?;
        if inputs
            .get("hash_refresh_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            let patch = patch_hash_signature_refresh(&event_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        let yaml_replacements = inputs.get("artifact_yaml_replacements");
        let body_replacements = inputs.get("markdown_body_replacements");
        let family_index = events_root.join("index.md");
        let index_match = index_archivo_md_match(&name);
        let has_migrate = optional_str(inputs, "entity_uuid_migrate").is_some();
        if has_migrate || yaml_replacements.is_some() || body_replacements.is_some() {
            return with_paths_rollback(&[&event_path, &family_index], || {
                if let Some(replacements) = yaml_replacements {
                    patch_artifact_yaml_replacements(&event_path, replacements)?;
                }
                let migration_meta = apply_entity_uuid_migrate(
                    repo,
                    inputs,
                    &family_index,
                    1,
                    &index_match,
                    &event_path,
                )?;
                if let Some(replacements) = body_replacements {
                    let (entity_uuid, old_hash, new_hash, version) =
                        patch_artifact_body_replacements(&event_path, replacements)?;
                    let n = sync_event_family_class_count(&family_index)?;
                    sync_events_root_family_count(repo, &effective_family, n)?;
                    let mut out = json!({
                        "artifact_event_md": event_path.strip_prefix(repo).unwrap_or(&event_path).to_string_lossy().replace('\\', "/"),
                        "artifact_events_index": family_index.strip_prefix(repo).unwrap_or(&family_index).to_string_lossy().replace('\\', "/"),
                        "handoff_entity_uuid": entity_uuid,
                        "handoff_hash_signature_new": new_hash,
                        "handoff_hash_signature_old": old_hash,
                        "handoff_version": version,
                    });
                    merge_migration_handoff(&mut out, &migration_meta);
                    return Ok(out);
                }
                let patch = patch_hash_signature_refresh(&event_path)?;
                let mut out = json!({
                    "handoff_entity_uuid": patch.entity_uuid,
                    "handoff_hash_signature_new": patch.new_hash,
                    "handoff_hash_signature_old": patch.old_hash,
                    "handoff_version": patch.version,
                });
                merge_migration_handoff(&mut out, &migration_meta);
                Ok(out)
            });
        }
        if inputs.get("implementation_source_git_apply").is_some() {
            let patch = patch_hash_signature_refresh(&event_path)?;
            return Ok(json!({
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        return Err(format!(
            "event update sin campo de mutación reconocido para {name}; no se regenera {}",
            event_path.display()
        ));
    }
    if lifecycle == "create" && event_path.is_file() {
        return Err(format!("Ya existe {}", event_path.display()));
    }

    let event_type = required_str(inputs, "event_type")?;
    let context = str_field(inputs, "event_context", "ecosystem-evolution");
    let version = str_field(inputs, "event_version", "1.0.0");
    let contract_ver = str_field(inputs, "events_contract_version", "1.1.0");
    let desc = str_field(inputs, "event_description", &format!("Clase de Evento {event_type}"));
    let payload_required = inputs.get("payload_required").cloned().unwrap_or_else(|| json!([]));
    let payload_optional = inputs.get("payload_optional").cloned().unwrap_or_else(|| json!([]));
    let payload_forbidden = inputs.get("payload_forbidden").cloned().unwrap_or_else(|| json!([]));
    let emitters = inputs.get("emitter_agents").cloned().unwrap_or_else(|| json!([]));

    let (event_uuid, handoff_hash_signature_old) = if lifecycle == "update" && event_path.is_file() {
        let fm = parse_frontmatter(&event_path)?;
        let uuid = fm
            .get("uuid")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .ok_or_else(|| format!("uuid ausente en {}", event_path.display()))?;
        let old_hash = fm
            .get("hash_signature")
            .and_then(|v| v.as_str())
            .map(str::to_string);
        (uuid, old_hash)
    } else {
        (generate_uuid(repo)?, None)
    };
    let hash_sig = sha256_canon(
        repo,
        &json!({
            "event_name": name,
            "event_type": event_type,
            "event_family": effective_family,
            "event_version": version,
            "event_context": context,
            "payload_required": payload_required,
            "payload_optional": payload_optional,
            "payload_forbidden": payload_forbidden,
        }),
    )?;
    let cap = capability_name(&name);

    let req_lines = list_lines(&payload_required, "*(ninguno)*");
    let opt_lines = list_lines(&payload_optional, "*(ninguno)*");
    let forb_lines = list_lines(&payload_forbidden, "*(ninguno)*");
    let emitter_lines = emitter_lines(&emitters);
    let subs_note = event_family_subscriptions_note(&effective_family, &event_type);

    let body = format!(
        r#"---
uuid: "{event_uuid}"
name: "{name}"
version: "{version}"
contract: "events-contract v{contract_ver}"
event_family: "{effective_family}"
event_type: "{event_type}"
context: "{context}"
capabilities:
  - "{cap}"
hash_signature: "{hash_sig}"
---

# Event: {event_type}

{desc}

## Payload ECST

### REQUIRED
{req_lines}

### OPTIONAL
{opt_lines}

### FORBIDDEN
{forb_lines}

## Emisores autorizados

{emitter_lines}

## Suscripciones

{subs_note}
"#
    );
    fs::create_dir_all(&events_root).map_err(|e| e.to_string())?;
    fs::write(&event_path, body).map_err(|e| e.to_string())?;

    let index_path = events_root.join("index.md");
    let row = format!(
        "| `{name}.md` | `{event_uuid}` | {name} | {event_type} | {version} | events-contract v{contract_ver} | {context} | `{cap}` |"
    );
    if index_path.is_file() {
        let mut idx = fs::read_to_string(&index_path).map_err(|e| e.to_string())?;
        if !idx.contains(&name) {
            let header = "| Archivo fuente | uuid | name | event_type | version | contract | context | Capabilities |\n|----------------|------|------|------------|---------|----------|---------|--------------|\n";
            if idx.contains("| Archivo fuente | uuid | name | event_type |") {
                idx = idx.replacen(header, &(header.to_string() + &row + "\n"), 1);
            } else {
                idx = format!("{}\n{row}\n", idx.trim_end());
            }
            fs::write(&index_path, idx).map_err(|e| e.to_string())?;
        }
    }
    let family_n = sync_event_family_class_count(&index_path)?;
    sync_events_root_family_count(repo, &effective_family, family_n)?;

    Ok(json!({
        "artifact_event_md": event_path.strip_prefix(repo).unwrap_or(&event_path).to_string_lossy().replace('\\', "/"),
        "artifact_events_index": index_path.strip_prefix(repo).unwrap_or(&index_path).to_string_lossy().replace('\\', "/"),
        "handoff_entity_uuid": event_uuid,
        "handoff_hash_signature_new": hash_sig,
        "handoff_hash_signature_old": handoff_hash_signature_old,
        "handoff_version": version,
    }))
}

fn optional_name(inputs: &Value, key: &str) -> Result<String, String> {
    if let Some(s) = inputs.get(key).and_then(|v| v.as_str()) {
        if !s.trim().is_empty() {
            return Ok(s.trim().to_string());
        }
    }
    if let Some(s) = inputs.get("entity_name").and_then(|v| v.as_str()) {
        if !s.trim().is_empty() {
            return Ok(s.trim().to_string());
        }
    }
    Err(format!("{key} requerido"))
}

fn list_lines(arr: &Value, empty: &str) -> String {
    arr.as_array()
        .map(|items| {
            if items.is_empty() {
                format!("- {empty}")
            } else {
                items
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| format!("- `{s}`")))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        })
        .unwrap_or_else(|| format!("- {empty}"))
}

fn emitter_lines(emitters: &Value) -> String {
    emitters
        .as_array()
        .map(|items| {
            if items.is_empty() {
                "- *(definir en forja completa)*".into()
            } else {
                items
                    .iter()
                    .filter_map(|v| v.as_str().map(|s| format!("- `{s}`")))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
        })
        .unwrap_or_else(|| "- *(definir en forja completa)*".into())
}

/// Forja nativa `daemon-creator` (L-FORGE): `{name}.md` + fila en `daemons/index.md`.
pub fn run_daemon_forge(repo: &Path, inputs: &Value) -> Result<Value, String> {
    let name = optional_name(inputs, "daemon_name")?;
    let lifecycle = resolve_lifecycle_operation(inputs, "create");
    if lifecycle == "update" && name.ends_with("-contract") {
        return update_meta_contract_artifact(repo, Some("daemons"), &name, inputs, Some("daemons_contract_version"));
    }
    let kebab = regex::Regex::new(r"^[a-z][a-z0-9]*(-[a-z0-9]+)*$").map_err(|e| e.to_string())?;
    if !kebab.is_match(&name) {
        return Err(format!("daemon_name no kebab-case: {name}"));
    }

    let daemons_root = repo.join("SddIA/daemons");
    let daemon_path = daemons_root.join(format!("{name}.md"));
    if let Some(skip) = idempotent_forge_handoff(&daemon_path, &lifecycle)? {
        return Ok(skip);
    }
    if lifecycle == "update" {
        if !daemon_path.is_file() {
            return Err(format!("daemon update: no existe {}", daemon_path.display()));
        }
        apply_implementation_source_git_apply(repo, inputs)?;
        if inputs
            .get("hash_refresh_only")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            let patch = patch_hash_signature_refresh(&daemon_path)?;
            return Ok(json!({
                "artifact_daemon_md": daemon_path.strip_prefix(repo).unwrap_or(&daemon_path).to_string_lossy().replace('\\', "/"),
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        let mut patched = false;
        let mut entity_uuid = String::new();
        let mut old_hash = String::new();
        let mut new_hash = String::new();
        let mut version = String::new();
        if let Some(replacements) = inputs.get("markdown_body_replacements") {
            if replacements
                .as_array()
                .map(|a| !a.is_empty())
                .unwrap_or(true)
            {
                let r = patch_artifact_body_replacements(&daemon_path, replacements)?;
                entity_uuid = r.0;
                old_hash = r.1;
                new_hash = r.2;
                version = r.3;
                patched = true;
            }
        }
        if inputs
            .get("daemon_declaration_patch")
            .and_then(|v| v.as_bool())
            == Some(true)
        {
            let declared_version = str_field(inputs, "daemon_version", "1.0.0");
            let jurisdiction = str_field(
                inputs,
                "daemon_jurisdiction",
                "Aislada — Ceguera Lógica. Solo inyecta eventos físicos en el bus",
            );
            let r = patch_daemon_declaration(
                &daemon_path,
                &daemons_root.join("index.md"),
                &name,
                &declared_version,
                &jurisdiction,
            )?;
            entity_uuid = r.0;
            if old_hash.is_empty() {
                old_hash = r.1;
            }
            new_hash = r.2;
            version = r.3;
            patched = true;
        }
        let extra_caps: Vec<String> = inputs
            .get("daemon_capabilities")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        if !extra_caps.is_empty() {
            let r = merge_daemon_capabilities(
                &daemon_path,
                &daemons_root.join("index.md"),
                &name,
                &extra_caps,
            )?;
            if !patched {
                old_hash = r.1;
            }
            entity_uuid = r.0;
            new_hash = r.2;
            version = r.3;
            patched = true;
        }
        if !patched && inputs.get("implementation_source_git_apply").is_some() {
            let patch = patch_hash_signature_refresh(&daemon_path)?;
            return Ok(json!({
                "artifact_daemon_md": daemon_path.strip_prefix(repo).unwrap_or(&daemon_path).to_string_lossy().replace('\\', "/"),
                "handoff_entity_uuid": patch.entity_uuid,
                "handoff_hash_signature_new": patch.new_hash,
                "handoff_hash_signature_old": patch.old_hash,
                "handoff_version": patch.version,
            }));
        }
        if !patched {
            return Err(
                "update de daemon sin parche; no se regenera el UUID".into(),
            );
        }
        if patched {
            return Ok(json!({
                "artifact_daemon_md": daemon_path.strip_prefix(repo).unwrap_or(&daemon_path).to_string_lossy().replace('\\', "/"),
                "handoff_entity_uuid": entity_uuid,
                "handoff_hash_signature_new": new_hash,
                "handoff_hash_signature_old": old_hash,
                "handoff_version": version,
            }));
        }
    }
    if lifecycle == "create" && daemon_path.is_file() {
        return Err(format!("Ya existe {}", daemon_path.display()));
    }

    let context = str_field(inputs, "daemon_context", "ecosystem-evolution");
    let version = str_field(inputs, "daemon_version", "1.0.0");
    let contract_ver = str_field(inputs, "daemons_contract_version", "1.0.0");
    let desc = str_field(
        inputs,
        "daemon_description",
        &format!("Centinela {name}"),
    );
    let jurisdiction = str_field(
        inputs,
        "daemon_jurisdiction",
        "Aislada — Ceguera Lógica. Solo inyecta eventos físicos en el bus",
    );
    let caps = inputs
        .get("daemon_capabilities")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let exec = inputs
        .get("daemon_execution")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let entrypoint = exec
        .get("entrypoint")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("SddIA/daemons/{name}.sh")
        .replace("{name}", &name);
    let runtime = exec
        .get("runtime")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("native-rust");
    let heartbeat = exec
        .get("heartbeat_interval_seconds")
        .and_then(|v| v.as_u64())
        .or_else(|| {
            exec.get("heartbeat_interval_seconds")
                .and_then(|v| v.as_i64())
                .map(|n| n as u64)
        })
        .unwrap_or(30);
    if heartbeat < 5 {
        return Err(format!(
            "heartbeat_interval_seconds debe ser ≥ 5 (recibido {heartbeat})"
        ));
    }

    let daemon_uuid = generate_uuid(repo)?;
    let hash_sig = sha256_canon(
        repo,
        &json!({
            "daemon_name": name,
            "daemon_version": version,
            "daemon_context": context,
            "daemon_capabilities": caps,
            "daemon_execution": {
                "entrypoint": entrypoint,
                "runtime": runtime,
                "heartbeat_interval_seconds": heartbeat,
            },
        }),
    )?;

    let cap_yaml = caps
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|v| v.as_str())
                .map(|s| format!("  - \"{s}\""))
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "  - \"daemon-heartbeat\"".into());

    let caps_index = caps
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|v| v.as_str())
                .map(|s| format!("`{s}`"))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "`daemon-heartbeat`".into());

    let body = format!(
        r#"---
uuid: "{daemon_uuid}"
name: "{name}"
version: "{version}"
contract: "daemons-contract v{contract_ver}"
context: "{context}"
hash_signature: "{hash_sig}"
capabilities:
{cap_yaml}
execution:
  entrypoint: "{entrypoint}"
  runtime: "{runtime}"
  heartbeat_interval_seconds: {heartbeat}
jurisdiction: "{jurisdiction}"
telemetry_provided: true
telemetry_schema:
  - "uptime_seconds"
  - "pid"
  - "status"
---

# {name}

{desc}

Forja: `daemon-creator` (porte nativo `run_daemon_forge`). UUID vía `action:crypto-broker`.
"#
    );
    fs::create_dir_all(&daemons_root).map_err(|e| e.to_string())?;
    fs::write(&daemon_path, body).map_err(|e| e.to_string())?;

    let index_path = daemons_root.join("index.md");
    let row = format!(
        "| `{name}.md` | `{daemon_uuid}` | {name} | {version} | daemons-contract v{contract_ver} | {context} | {caps_index} | {heartbeat} |"
    );
    append_row(&index_path, &row, &name)?;
    sync_daemons_index_census(&index_path)?;

    Ok(json!({
        "artifact_daemon_md": daemon_path.strip_prefix(repo).unwrap_or(&daemon_path).to_string_lossy().replace('\\', "/"),
        "artifact_daemons_index": index_path.strip_prefix(repo).unwrap_or(&index_path).to_string_lossy().replace('\\', "/"),
        "handoff_entity_uuid": daemon_uuid,
        "handoff_hash_signature_new": hash_sig,
        "handoff_hash_signature_old": null,
        "handoff_version": version,
    }))
}

pub fn materialize_by_inputs(repo: &Path, inputs: &Value) -> Result<Value, String> {
    if let Some(class) = inputs.get("entity_class").and_then(|v| v.as_str()) {
        return match class {
            "tool" => run_tool_forge(repo, inputs),
            "action" => run_action_forge(repo, inputs),
            "process" => run_process_forge(repo, inputs),
            "agent" => run_agent_forge(repo, inputs),
            "norm" => run_norm_forge(repo, inputs),
            "codex" => run_codex_forge(repo, inputs),
            "suite" => run_suite_forge(repo, inputs),
            "skill" => run_skill_forge(repo, inputs),
            "event" => run_event_forge(repo, inputs),
            "daemon" => run_daemon_forge(repo, inputs),
            "capability-contract" => super::capability_contract::run_capability_contract_forge(repo, inputs),
            other => Err(format!("entity_class no soportada en forja nativa: {other}")),
        };
    }
    if inputs.get("daemon_name").is_some() {
        return run_daemon_forge(repo, inputs);
    }
    if inputs.get("skill_name").is_some()
        || (inputs.get("skill_inputs_schema").is_some() && inputs.get("skill_context").is_some())
    {
        return run_skill_forge(repo, inputs);
    }
    if inputs.get("event_type").is_some() || inputs.get("event_name").is_some() {
        return run_event_forge(repo, inputs);
    }
    if inputs.get("tool_name").is_some() {
        return run_tool_forge(repo, inputs);
    }
    if inputs.get("action_name").is_some() {
        return run_action_forge(repo, inputs);
    }
    if inputs.get("process_name").is_some() {
        return run_process_forge(repo, inputs);
    }
    if inputs.get("agent_name").is_some() {
        return run_agent_forge(repo, inputs);
    }
    if inputs.get("tactical_norm_name").is_some() {
        return run_norm_forge(repo, inputs);
    }
    if inputs.get("domain_codex_slug").is_some() {
        return run_codex_forge(repo, inputs);
    }
    if inputs.get("suite_name").is_some() || inputs.get("atomic_nodes").is_some() {
        return run_suite_forge(repo, inputs);
    }
    Err("Forja física no disponible para esta forma de inputs".into())
}
