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

fn resolve_meta_contract_path(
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

fn update_meta_contract_artifact(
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forges::common::canon_json_sorted;
    use std::fs;

    fn forge_lab_scope() -> crate::engine::eda_port::test_lab::ParallelLabGuard {
        crate::engine::eda_port::test_lab::ParallelLabGuard::acquire()
    }

    fn fixture_cumulo(repo: &Path, domain_roots: &[&str]) {
        let core = repo.join("SddIA/core");
        fs::create_dir_all(&core).unwrap();
        let roots_json: Value = domain_roots.iter().map(|s| json!(s)).collect();
        let cfg = json!({
            "version": "1.6.0",
            "directories": {
                "process": "SddIA/process",
                "process_domain_roots": roots_json
            }
        });
        fs::write(
            core.join("cumulo.paths.json"),
            serde_json::to_string_pretty(&cfg).unwrap(),
        )
        .unwrap();
    }

    fn write_index(path: &Path) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(
            path,
            "| Name | UUID | Versión | Context | Aliases | Descripción |\n|------|------|---------|---------|---------|-------------|\n",
        )
        .unwrap();
    }

    fn write_minimal_process(dir: &Path, name: &str) {
        fs::create_dir_all(dir).unwrap();
        fs::write(
            dir.join(format!("{name}.md")),
            format!(
                "---\nname: \"{name}\"\nuuid: \"00000000-0000-4000-8000-000000000099\"\nversion: \"1.0.0\"\nphases: []\n---\n# {name}\n"
            ),
        )
        .unwrap();
    }

    #[test]
    fn tool_forge_hash_signature_deterministic_with_lab_sha256() {
        let _scope = forge_lab_scope();
        std::env::set_var("SDDIA_FORGE_LAB_SHA256", "abc123deadbeef");
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "11111111-1111-4111-8111-111111111111");
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fs::create_dir_all(repo.join(".SddIA/tools")).unwrap();
        fs::write(
            repo.join(".SddIA/tools/index.md"),
            "| Archivo fuente | uuid | name | version | contract | context | Capabilities |\n|----------------|------|------|---------|------------|---------|--------------|\n",
        )
        .unwrap();

        let inputs = json!({
            "entity_class": "tool",
            "tool_name": "forge-parity-lab",
            "scope": "local",
            "execution_logic": "lab",
            "lifecycle_operation": "create",
        });
        let out = run_tool_forge(repo, &inputs).expect("forge");
        assert_eq!(
            out.get("handoff_hash_signature_new"),
            Some(&json!("sha256:abc123deadbeef"))
        );
        let body = fs::read_to_string(repo.join(".SddIA/tools/forge-parity-lab.md")).unwrap();
        assert!(body.contains("sha256:abc123deadbeef"));
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");
        std::env::remove_var("SDDIA_FORGE_LAB_UUID");
    }

    #[test]
    fn update_existing_tool_without_patch_is_error() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/tools")).unwrap();
        let md = repo.join("SddIA/tools/keep-me.md");
        fs::write(
            &md,
            r#"---
uuid: "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee"
name: "keep-me"
version: "1.0.0"
hash_signature: "sha256:abc"
---
body
"#,
        )
        .unwrap();
        let err = run_tool_forge(
            repo,
            &json!({
                "tool_name": "keep-me",
                "lifecycle_operation": "update",
            }),
        )
        .expect_err("update sin parche");
        assert!(err.contains("sin parche reconocido"));
        let body = fs::read_to_string(&md).unwrap();
        assert!(body.contains("eeeeeeeeeeee"));
    }

    #[test]
    fn update_existing_skill_without_patch_is_error() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fs::create_dir_all(repo.join("SddIA/skills")).unwrap();
        let md = repo.join("SddIA/skills/keep-skill.md");
        fs::write(
            &md,
            r#"---
uuid: "bbbbbbbb-cccc-4ddd-8eee-ffffffffffff"
name: "keep-skill"
version: "1.0.0"
hash_signature: "sha256:def"
---
body
"#,
        )
        .unwrap();
        let err = run_skill_forge(
            repo,
            &json!({
                "skill_name": "keep-skill",
                "lifecycle_operation": "update",
            }),
        )
        .expect_err("update sin parche");
        assert!(err.contains("sin parche reconocido"));
        let body = fs::read_to_string(&md).unwrap();
        assert!(body.contains("ffffffffffff"));
    }

    #[test]
    fn tool_forge_canon_matches_python_shape() {
        let canon = json!({"tool_name": "x", "tool_context": "ecosystem-evolution", "scope": "local"});
        assert_eq!(
            canon_json_sorted(&canon),
            r#"{"scope":"local","tool_context":"ecosystem-evolution","tool_name":"x"}"#
        );
    }

    #[test]
    fn process_forge_update_with_phases_adds_requires_capability_preserves_inputs() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        let process_dir = repo.join("SddIA/process");
        fs::create_dir_all(&process_dir).unwrap();
        fs::write(
            repo.join("SddIA/process/index.md"),
            "| Name | UUID | Versión | Context | Aliases | Descripción |\n|------|------|---------|---------|---------|-------------|\n| di-patch-lab | aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee | 1.0.0 | ecosystem-evolution | — | lab |\n",
        )
        .unwrap();
        let md = process_dir.join("di-patch-lab.md");
        fs::write(
            &md,
            r#"---
uuid: "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee"
name: "di-patch-lab"
version: "1.0.0"
contract: "process-contract v1.4.0"
context: "ecosystem-evolution"
hash_signature: sha256:deadbeef
inputs:
  - "foo": "bar"
outputs:
  - "baz": "qux"
phases:
  - name: "Forja"
    intent: "escribir"
    delegates_to:
      - "skill:filesystem-manager"
  - name: "Indexación"
    intent: "índice"
    delegates_to:
      - "skill:filesystem-manager"
      - "agent:cumulo"
phase_invocations:
  - phase_name: "Forja"
    invocations: []
---

# di-patch-lab

cuerpo preservado
"#,
        )
        .unwrap();

        let phases = json!([
            {
                "name": "Forja",
                "intent": "escribir",
                "requires_capability": [{
                    "id": "fs:persist",
                    "contract": "fs.persist",
                    "version": ">=1.0.0"
                }],
                "delegates_to": ["action:crypto-broker"]
            },
            {
                "name": "Indexación",
                "intent": "índice",
                "requires_capability": [{
                    "id": "fs:persist",
                    "contract": "fs.persist",
                    "version": ">=1.0.0"
                }],
                "delegates_to": ["agent:cumulo"]
            }
        ]);
        let inputs = json!({
            "process_name": "di-patch-lab",
            "lifecycle_operation": "update",
            "process_phases": phases,
            "process_version": "1.0.1",
        });
        let out = run_process_forge(repo, &inputs).expect("update forge");
        assert_eq!(out["handoff_version"], json!("1.0.1"));
        assert_eq!(
            out["handoff_entity_uuid"],
            json!("aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee")
        );
        assert!(out["handoff_hash_signature_new"]
            .as_str()
            .unwrap_or("")
            .starts_with("sha256:"));
        assert_eq!(out["resolved_process_root"], json!("SddIA/process"));
        assert_eq!(out["process_jurisdiction_applied"], json!("core"));

        let body = fs::read_to_string(&md).unwrap();
        assert!(body.contains("requires_capability"));
        assert!(body.contains("fs:persist"));
        assert!(body.contains("cuerpo preservado"));
        assert!(body.contains("phase_invocations"));
        assert!(body.contains("inputs:"));
        assert!(body.contains("outputs:"));
        assert!(body.contains("foo"));
        assert!(!body.contains("skill:filesystem-manager"));
        assert!(body.contains("1.0.1"));

        let idx = fs::read_to_string(repo.join("SddIA/process/index.md")).unwrap();
        assert!(idx.contains("| di-patch-lab |") && idx.contains("1.0.1"));
    }

    #[test]
    fn process_forge_update_without_phases_remains_hash_only() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        let process_dir = repo.join("SddIA/process");
        fs::create_dir_all(&process_dir).unwrap();
        let md = process_dir.join("hash-only-lab.md");
        fs::write(
            &md,
            r#"---
uuid: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb"
name: "hash-only-lab"
version: "2.0.0"
contract: "process-contract v1.4.0"
context: "ecosystem-evolution"
hash_signature: sha256:1111111111111111111111111111111111111111111111111111111111111111
phases:
  - name: "A"
    intent: "x"
    delegates_to:
      - "agent:cumulo"
---

# hash-only-lab
"#,
        )
        .unwrap();
        let before = fs::read_to_string(&md).unwrap();
        let err_empty = run_process_forge(
            repo,
            &json!({
                "process_name": "hash-only-lab",
                "lifecycle_operation": "update",
            }),
        )
        .unwrap_err();
        assert!(err_empty.contains("sin campo de mutación reconocido"), "{err_empty}");

        let out = run_process_forge(
            repo,
            &json!({
                "process_name": "hash-only-lab",
                "lifecycle_operation": "update",
                "hash_refresh_only": true,
            }),
        )
        .expect("hash-only");
        assert_eq!(out["handoff_version"], json!("2.0.0"));
        let after = fs::read_to_string(&md).unwrap();
        assert!(after.contains("name: \"hash-only-lab\"") || after.contains("name: hash-only-lab"));
        assert!(after.contains("intent: \"x\"") || after.contains("intent: x"));
        // version unchanged
        assert!(after.contains("2.0.0"));
        assert_ne!(before, after); // hash_signature refreshed
    }

    #[test]
    fn process_forge_body_replacement_seals_phases_hash_not_artifact_hash() {
        use super::parse_frontmatter;
        use crate::forges::common::sha256_phases_integrity;
        use sha2::{Digest, Sha256};

        fn artifact_hash_without_signature_line(raw: &str) -> String {
            let stripped = raw
                .lines()
                .filter(|l| !l.trim_start().starts_with("hash_signature:"))
                .collect::<Vec<_>>()
                .join("\n");
            format!("sha256:{:x}", Sha256::digest(stripped.as_bytes()))
        }

        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        let process_dir = repo.join("SddIA/process");
        fs::create_dir_all(&process_dir).unwrap();
        let md = process_dir.join("body-repl-lab.md");
        fs::write(
            &md,
            r#"---
uuid: "cccccccc-cccc-4ccc-8ccc-cccccccccccc"
name: "body-repl-lab"
version: "1.0.0"
contract: "process-contract v1.4.0"
context: "ecosystem-evolution"
hash_signature: "sha256:old"
phases:
  - name: "Fase"
    intent: "intent original"
    delegates_to:
      - "agent:tekton"
---

# body-repl-lab

NOTA_BACKFILL
"#,
        )
        .unwrap();

        let out = run_process_forge(
            repo,
            &json!({
                "process_name": "body-repl-lab",
                "lifecycle_operation": "update",
                "markdown_body_replacements": [{
                    "from": "NOTA_BACKFILL",
                    "to": "backfill-manifest.json documentado en cuerpo."
                }]
            }),
        )
        .expect("forge");

        let text = fs::read_to_string(&md).unwrap();
        assert!(text.contains("backfill-manifest.json documentado en cuerpo."));
        let fm = parse_frontmatter(&md).expect("fm");
        let phases = fm.get("phases").expect("phases");
        let expected = sha256_phases_integrity(phases);
        let stored = fm.get("hash_signature").and_then(|v| v.as_str()).unwrap();
        assert_eq!(stored, expected.as_str());
        assert_eq!(out["handoff_hash_signature_new"].as_str().unwrap(), expected);
        let artifact_hash = artifact_hash_without_signature_line(&text);
        assert_ne!(stored, artifact_hash.as_str());
    }

    #[test]
    fn ac_juris_domain_flag_writes_domain_root() {
        let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        write_index(&repo.join("SddIA/process/index.md"));
        write_index(&repo.join(domain).join("index.md"));
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "cccccccc-cccc-4ccc-8ccc-cccccccccccc");
        std::env::set_var("SDDIA_FORGE_LAB_SHA256", "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd");

        let out = run_process_forge(
            repo,
            &json!({
                "process_name": "lab-domain-juris",
                "process_jurisdiction": "domain",
                "process_description": "alta domain",
                "lifecycle_operation": "create",
            }),
        )
        .expect("domain forge");

        assert_eq!(out["process_jurisdiction_applied"], json!("domain"));
        assert_eq!(out["resolved_process_root"], json!(domain));
        assert!(repo.join(domain).join("lab-domain-juris.md").is_file());
        assert!(!repo.join("SddIA/process/lab-domain-juris.md").exists());
        let core_idx = fs::read_to_string(repo.join("SddIA/process/index.md")).unwrap();
        assert!(!core_idx.contains("lab-domain-juris"));
        let dom_idx = fs::read_to_string(repo.join(domain).join("index.md")).unwrap();
        assert!(dom_idx.contains("lab-domain-juris"));
        // AC-RESOLVE-COMPAT: post-alta domain
        let resolved = resolve_process_path(repo, "lab-domain-juris").unwrap();
        assert!(resolved.ends_with("lab-domain-juris.md"));
        assert!(resolved.to_string_lossy().contains("codex-software-engineering"));

        std::env::remove_var("SDDIA_FORGE_LAB_UUID");
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");
    }

    #[test]
    fn ac_juris_default_non_membership_writes_core() {
        let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        write_index(&repo.join("SddIA/process/index.md"));
        fs::create_dir_all(repo.join(domain)).unwrap();
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "dddddddd-dddd-4ddd-8ddd-dddddddddddd");
        std::env::set_var("SDDIA_FORGE_LAB_SHA256", "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee");

        let out = run_process_forge(
            repo,
            &json!({
                "process_name": "lab-core-default",
                "process_description": "alta core",
                "lifecycle_operation": "create",
            }),
        )
        .expect("core forge");

        assert_eq!(out["process_jurisdiction_applied"], json!("core"));
        assert_eq!(out["resolved_process_root"], json!("SddIA/process"));
        assert!(repo.join("SddIA/process/lab-core-default.md").is_file());
        assert!(!repo.join(domain).join("lab-core-default.md").exists());

        std::env::remove_var("SDDIA_FORGE_LAB_UUID");
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");
    }

    #[test]
    fn ac_uniq_packing_name_blocks_core_create() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        write_minimal_process(&repo.join(domain), "feature");
        write_index(&repo.join("SddIA/process/index.md"));

        let err = run_process_forge(
            repo,
            &json!({
                "process_name": "feature",
                "process_jurisdiction": "core",
                "lifecycle_operation": "create",
            }),
        )
        .expect_err("must abort L-UNIQ-MULTI");
        assert!(err.contains("L-UNIQ-MULTI"), "got {err}");
        assert!(!repo.join("SddIA/process/feature.md").exists());
    }

    #[test]
    fn ev_aud_003_create_persists_requested_phases_not_stub() {
        let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        write_index(&repo.join("SddIA/process/index.md"));
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa");
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");

        let phases = json!([
            {"id": "validacion_inputs", "name": "Validación de inputs", "intent": "comprobar contrato"},
            {"id": "forja_archivo", "name": "Forja del archivo", "intent": "persistir fases"}
        ]);
        let out = run_process_forge(
            repo,
            &json!({
                "process_name": "lab-full-contract",
                "process_description": "EV-AUD-003",
                "lifecycle_operation": "create",
                "process_phases": phases,
                "workspace_template": ".SddIA/workspaces/{process_name}/{execution_id}/",
                "process_inputs": [{"process_name": "kebab"}],
                "process_outputs": [{"artifact_process_md": "path"}],
            }),
        )
        .expect("create full contract");

        let md = repo.join("SddIA/process/lab-full-contract.md");
        let body = fs::read_to_string(&md).unwrap();
        assert!(body.contains("Validación de inputs"), "got:\n{body}");
        assert!(body.contains("Forja del archivo"), "got:\n{body}");
        assert!(!body.contains("Fase inicial"), "stub leaked:\n{body}");
        assert!(body.contains("workspace_template:"));
        assert!(body.contains("inputs:"));
        assert!(body.contains("outputs:"));
        assert!(out["handoff_hash_signature_new"]
            .as_str()
            .unwrap_or("")
            .starts_with("sha256:"));
        assert_ne!(
            out["handoff_hash_signature_new"].as_str().unwrap_or(""),
            "sha256:pending"
        );
        crate::engine::verify_process_integrity::verify(repo)
            .unwrap_or_else(|e| panic!("integrity: {e:?}"));
        let idx = fs::read_to_string(repo.join("SddIA/process/index.md")).unwrap();
        assert!(idx.contains("aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"));
        assert!(idx.contains("lab-full-contract"));
        assert!(idx.contains("EV-AUD-003"));

        let again = run_process_forge(
            repo,
            &json!({
                "process_name": "lab-full-contract",
                "lifecycle_operation": "create",
                "process_phases": phases,
            }),
        )
        .expect("idempotent create");
        assert_eq!(again.get("idempotent"), Some(&json!(true)));

        std::env::remove_var("SDDIA_FORGE_LAB_UUID");
    }

    #[test]
    fn ev_aud_003_evolution_audit_fixture_recreates_without_stub() {
        let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        write_index(&repo.join("SddIA/process/index.md"));
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "8f4b09da-e277-4fc2-9890-8a363fa8a96f");
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");

        let phases = json!([
            {
                "id": "inventario_normalizado",
                "name": "Inventario normalizado",
                "intent": "Resolver evolution_root_ref vía Cúmulo",
                "delegates_to": ["agent:cumulo", "agent:argos"]
            },
            {
                "id": "clasificacion_relevancia",
                "name": "Clasificación de relevancia",
                "intent": "Asignar R1-R5",
                "delegates_to": ["agent:argos"]
            },
            {
                "id": "validacion_material",
                "name": "Validación material",
                "intent": "Contrastar evidencia vigente",
                "delegates_to": ["agent:argos"]
            },
            {
                "id": "persistencia_oficial",
                "name": "Persistencia oficial",
                "intent": "Persistir informe",
                "requires_capability": [{
                    "id": "fs:persist",
                    "contract": "fs.persist",
                    "version": ">=1.0.0"
                }]
            },
            {
                "id": "protocolo_acero",
                "name": "Protocolo de Acero",
                "intent": "Revisar contradicciones",
                "delegates_to": ["agent:argos"]
            }
        ]);
        let out = run_process_forge(
            repo,
            &json!({
                "process_name": "evolution-audit",
                "process_description": "Auditoría periódica del registro evolution",
                "process_context": ["quality-assurance", "filesystem-ops"],
                "process_version": "1.0.0",
                "process_contract_version": "1.4.0",
                "lifecycle_operation": "create",
                "workspace_template": ".SddIA/workspaces/{process_name}/{execution_id}/",
                "process_inputs": [
                    {"audit_date": "Fecha ISO de corte de la auditoría"},
                    {"mode": "Enum estricto: full | since_last"}
                ],
                "process_outputs": [
                    {"audit_report_path": "Informe oficial versionado"}
                ],
                "process_phases": phases,
            }),
        )
        .expect("evolution-audit fixture");

        let body = fs::read_to_string(repo.join("SddIA/process/evolution-audit.md")).unwrap();
        assert!(body.contains("Inventario normalizado"));
        assert!(body.contains("Protocolo de Acero"));
        assert!(body.contains("fs:persist"));
        assert!(body.contains("quality-assurance"));
        assert!(!body.contains("Fase inicial"));
        crate::engine::verify_process_integrity::verify(repo)
            .unwrap_or_else(|e| panic!("evolution-audit integrity: {e:?}"));
        let idx = fs::read_to_string(repo.join("SddIA/process/index.md")).unwrap();
        assert!(idx.contains("8f4b09da-e277-4fc2-9890-8a363fa8a96f"));
        assert!(idx.contains("quality-assurance, filesystem-ops"));
        assert_eq!(
            out["handoff_entity_uuid"],
            json!("8f4b09da-e277-4fc2-9890-8a363fa8a96f")
        );

        std::env::remove_var("SDDIA_FORGE_LAB_UUID");
    }

    #[test]
    fn ev_aud_003_create_fail_closed_deletes_artifact_if_index_write_fails() {
        let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        write_index(&repo.join("SddIA/process/index.md"));
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb");
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");

        let idx = repo.join("SddIA/process/index.md");
        let mut perms = fs::metadata(&idx).unwrap().permissions();
        perms.set_readonly(true);
        fs::set_permissions(&idx, perms).unwrap();

        let err = run_process_forge(
            repo,
            &json!({
                "process_name": "lab-fail-closed",
                "process_description": "EV-AUD-003 fail-closed",
                "lifecycle_operation": "create",
                "process_phases": [{"name": "Solo", "intent": "borrar si índice falla"}],
            }),
        )
        .expect_err("index write must fail");
        assert!(!err.is_empty(), "got {err}");
        assert!(
            !repo.join("SddIA/process/lab-fail-closed.md").exists(),
            "artefacto huérfano"
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut restore = fs::metadata(&idx).unwrap().permissions();
            restore.set_mode(0o644);
            let _ = fs::set_permissions(&idx, restore);
        }
        #[cfg(not(unix))]
        {
            let mut restore = fs::metadata(&idx).unwrap().permissions();
            restore.set_readonly(false);
            let _ = fs::set_permissions(&idx, restore);
        }
        std::env::remove_var("SDDIA_FORGE_LAB_UUID");
    }

    #[test]
    fn resolve_event_contract_prefers_codex_delivery_committed() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let path = resolve_event_contract(&repo, "delivery-committed").expect("resolve");
        let s = path.to_string_lossy();
        assert!(
            s.contains("codex-software-engineering"),
            "expected codex path, got {s}"
        );
    }

    #[test]
    fn hash_refresh_delivery_committed_targets_codex() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let stray = repo.join("SddIA/events/domain/delivery-committed.md");
        let _ = fs::remove_file(&stray);
        let codex = repo.join(
            "SddIA/library/codexes/codex-software-engineering/events/delivery-committed.md",
        );
        assert!(codex.is_file(), "missing codex delivery-committed");
        let out = run_event_forge(
            &repo,
            &json!({
                "entity_class": "event",
                "lifecycle_operation": "update",
                "event_name": "delivery-committed",
                "event_family": "domain",
                "hash_refresh_only": true,
            }),
        )
        .expect("hash refresh");
        assert_eq!(
            out.get("handoff_entity_uuid").and_then(|v| v.as_str()),
            Some("b1c2d3e4-f5a6-4b7c-8d9e-0a1b2c3d4e5f")
        );
        let fm = crate::forges::common::parse_frontmatter(&codex).expect("fm");
        assert!(fm.get("hash_signature").is_some());
    }

    #[test]
    fn event_hash_refresh_update_on_repo_work_initiated() {
        let repo = crate::core::repo::find_repo_root().expect("repo");
        let path = repo.join("SddIA/events/domain/work-initiated.md");
        assert!(path.is_file(), "missing {}", path.display());
        let out = run_event_forge(
            &repo,
            &json!({
                "entity_class": "event",
                "lifecycle_operation": "update",
                "event_name": "work-initiated",
                "event_family": "domain",
                "hash_refresh_only": true,
            }),
        )
        .expect("hash refresh");
        assert!(out.get("handoff_entity_uuid").is_some());
    }

    #[test]
    fn ac_uniq_alias_cross_root_aborts() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        fs::create_dir_all(repo.join(domain)).unwrap();
        fs::write(
            repo.join(domain).join("packed-alias.md"),
            "---\nname: \"packed-alias\"\naliases:\n  - \"ghost-alias\"\nuuid: \"00000000-0000-4000-8000-000000000077\"\nversion: \"1.0.0\"\nphases: []\n---\n# packed-alias\n",
        )
        .unwrap();
        write_index(&repo.join("SddIA/process/index.md"));

        let err = run_process_forge(
            repo,
            &json!({
                "process_name": "ghost-alias",
                "lifecycle_operation": "create",
            }),
        )
        .expect_err("alias cross-root");
        assert!(err.contains("L-UNIQ-MULTI"), "got {err}");
    }

    #[test]
    fn ac_smoke_domain_no_core_executable() {
        // AC-SMOKE: alta domain no deja artefacto bajo SddIA/process/
        let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        let domain = "SddIA/library/codexes/codex-software-engineering/process";
        fixture_cumulo(repo, &[domain]);
        write_index(&repo.join("SddIA/process/index.md"));
        write_index(&repo.join(domain).join("index.md"));
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "eeeeeeee-eeee-4eee-8eee-eeeeeeeeeeee");
        std::env::set_var("SDDIA_FORGE_LAB_SHA256", "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff");

        run_process_forge(
            repo,
            &json!({
                "process_name": "smoke-software-lab",
                "process_jurisdiction": "domain",
                "lifecycle_operation": "create",
            }),
        )
        .expect("smoke");

        assert!(!repo.join("SddIA/process/smoke-software-lab.md").exists());
        assert!(repo.join(domain).join("smoke-software-lab.md").is_file());
        let core_idx = fs::read_to_string(repo.join("SddIA/process/index.md")).unwrap();
        assert!(!core_idx.contains("smoke-software-lab"));

        std::env::remove_var("SDDIA_FORGE_LAB_UUID");
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");
    }

    #[test]
    fn run_norm_forge_emits_dependencies_and_hard_constraints() {
        let _scope = forge_lab_scope();
        let tmp = tempfile::tempdir().expect("tempdir");
        let repo = tmp.path();
        fixture_cumulo(repo, &[]);
        let norms_dir = repo.join("SddIA/library/norms");
        fs::create_dir_all(&norms_dir).unwrap();
        fs::write(
            norms_dir.join("index.md"),
            "| Archivo fuente | uuid | name | version | scope | category |\n|----------------|------|------|---------|-------|----------|\n",
        )
        .unwrap();
        std::env::set_var("SDDIA_FORGE_LAB_UUID", "f0b8ce4a-2f79-4516-bee0-acfe0d25bd58");
        std::env::set_var(
            "SDDIA_FORGE_LAB_SHA256",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        );

        run_norm_forge(
            repo,
            &json!({
                "tactical_norm_name": "lab-norm",
                "tactical_norm_version": "1.0.0",
                "tactical_norm_friction": "Directriz de prueba.",
                "tactical_norm_hard_constraints": "- Prohibido X.",
                "tactical_norm_dependencies": ["4c448c82-de41-460f-b24f-82a84fa5ed69"],
                "lifecycle_operation": "create",
            }),
        )
        .expect("norm forge");

        let norm_file = norms_dir.join("lab-norm.md");
        let norm_path = if norm_file.is_file() {
            norm_file
        } else {
            repo.join("SddIA/norms/lab-norm.md")
        };
        let body = fs::read_to_string(&norm_path).unwrap();
        assert!(body.contains("dependencies:"));
        assert!(body.contains("4c448c82-de41-460f-b24f-82a84fa5ed69"));
        assert!(body.contains("## Directriz Core"));
        assert!(body.contains("## Restricciones Duras (Aduana de Fricción)"));
        assert!(body.contains("- Prohibido X."));

        std::env::remove_var("SDDIA_FORGE_LAB_UUID");
        std::env::remove_var("SDDIA_FORGE_LAB_SHA256");
    }

    #[test]
    fn cognitive_role_index_does_not_add_a_row() {
        let dir = std::env::temp_dir().join(format!("eda-redb-06-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("SddIA/agents")).unwrap();
        fs::write(
            dir.join("SddIA/agents/cerbero.md"),
            "---\nuuid: \"u\"\nname: \"cerbero\"\nversion: \"1.0.0\"\nallowed_policies:\n  - \"knowledge-management\"\nllm_profile:\n  tier: \"none\"\n---\n\n# Agente\n",
        )
        .unwrap();
        let index = dir.join("SddIA/agents/index.md");
        fs::write(
            &index,
            "# x\n\n| Archivo fuente | uuid | name | version | contract | Allowed policies |\n|----------------|------|------|---------|----------|------------------|\n| `cerbero.md` | `u` | cerbero | 1.0.0 | agents-contract v1.0.0 | `knowledge-management` |\n",
        )
        .unwrap();
        let before = fs::read_to_string(&index)
            .unwrap()
            .lines()
            .filter(|l| l.contains("`cerbero.md`"))
            .count();
        run_agent_forge(
            &dir,
            &json!({
                "agent_name": "cerbero",
                "lifecycle_operation": "update",
                "cognitive_role_descriptor": "Peaje RBAC determinista",
            }),
        )
        .expect("descriptor");
        let text = fs::read_to_string(dir.join("SddIA/agents/cerbero.md")).unwrap();
        assert!(text.contains("cognitive_role_descriptor: \"Peaje RBAC determinista\""));
        assert!(text.contains("tier: \"none\""));
        assert!(text.contains("knowledge-management"));
        let index_text = fs::read_to_string(&index).unwrap();
        let after = index_text
            .lines()
            .filter(|l| l.contains("`cerbero.md`"))
            .count();
        assert_eq!(before, after);
        assert!(index_text.contains("Cognitive role"));
        assert!(index_text.contains("Peaje RBAC determinista"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn catalog_cognitive_roles_match_the_contract() {
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let contract = fs::read_to_string(repo.join("SddIA/agents/agents-contract.md")).unwrap();
        assert!(contract.contains("contract_version: \"1.3.0\""));
        let index = fs::read_to_string(repo.join("SddIA/agents/index.md")).unwrap();
        let rows = index
            .lines()
            .filter(|l| l.trim_start().starts_with('|') && l.contains(".md`"))
            .count();
        assert_eq!(rows, 7);
        assert!(!index.to_lowercase().contains("aiua"));
        assert!(!index.to_lowercase().contains("aiúa"));
        for (name, tier, desc) in [
            ("cerbero", "none", "Peaje RBAC determinista"),
            ("cumulo", "none", "SSOT de topología e índices"),
            ("radamanto", "none", "Actuario de umbrales sobre telemetría"),
            ("argos", "medium", "Juez de artefactos; síntesis solo tras evidencia de cápsulas"),
            ("tekton", "low", "Ejecución táctica según especificación"),
            ("dedalo", "high", "Diseño de especificación y blueprint de proceso"),
            ("mayeuta", "high", "Estabilización de requisitos y auditoría Kaizen de fracturas"),
        ] {
            let body = fs::read_to_string(repo.join(format!("SddIA/agents/{name}.md"))).unwrap();
            let delims = body.lines().filter(|l| l.trim() == "---").count();
            assert_eq!(delims, 2, "{name}");
            assert!(body.contains(&format!("cognitive_role_descriptor: \"{desc}\"")), "{name}");
            assert!(body.contains(&format!("tier: \"{tier}\"")), "{name}");
            assert!(index.contains(desc), "{name}");
        }
        let constitution = fs::read_to_string(repo.join("SddIA/CONSTITUTION_CORE.md")).unwrap();
        assert!(constitution.contains("Filtro C (Necesidad)"));
        assert!(constitution.contains("Filtro A (Lógica)"));
        assert!(constitution.contains("Filtro B (Esencia)"));
        assert!(constitution.contains("Protocolo de Acero"));
        assert!(constitution.contains("Cicatriz Rúnica"));
    }

    #[test]
    fn operation_alias_and_precedence_with_lifecycle_operation() {
        assert_eq!(
            resolve_lifecycle_operation(&json!({"operation": "update"}), "create"),
            "update"
        );
        assert_eq!(
            resolve_lifecycle_operation(
                &json!({"lifecycle_operation": "update", "operation": "create"}),
                "create"
            ),
            "update"
        );
        assert_eq!(resolve_lifecycle_operation(&json!({}), "create"), "create");
    }

    #[test]
    fn update_without_recognized_mutation_fails_loud_and_hash_refresh_succeeds() {
        let _g = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let td = tempfile::tempdir().unwrap();
        let dir = td.path().to_path_buf();
        fs::create_dir_all(dir.join("SddIA/core")).unwrap();
        fs::create_dir_all(dir.join("SddIA/process")).unwrap();
        fs::create_dir_all(dir.join("SddIA/events/domain")).unwrap();
        fs::create_dir_all(dir.join("SddIA/suites")).unwrap();
        fs::create_dir_all(dir.join("SddIA/tools")).unwrap();
        fs::write(
            dir.join("SddIA/core/cumulo.paths.json"),
            r#"{"directories":{"process":"SddIA/process","process_domain_roots":[]}}"#,
        )
        .unwrap();

        let proc_md = "---\nuuid: \"u-proc\"\nname: demo-proc\nversion: \"1.0.0\"\ncontext:\n- ecosystem-evolution\nhash_signature: sha256:0000\nphases:\n- name: Paso 1\n  intent: hacer algo\n---\n\n# demo-proc\n";
        fs::write(dir.join("SddIA/process/demo-proc.md"), proc_md).unwrap();

        let err_proc = run_process_forge(
            &dir,
            &json!({"process_name": "demo-proc", "operation": "update"}),
        )
        .unwrap_err();
        assert!(err_proc.contains("sin campo de mutación reconocido"), "{err_proc}");

        let ok_refresh = run_process_forge(
            &dir,
            &json!({
                "process_name": "demo-proc",
                "operation": "update",
                "hash_refresh_only": true,
            }),
        )
        .expect("hash_refresh_only debe contar como mutación reconocida (D-E3)");
        assert_eq!(ok_refresh["handoff_entity_uuid"], json!("u-proc"));
        assert!(ok_refresh.get("idempotent").is_none());

        fs::write(
            dir.join("SddIA/events/domain/demo-evt.md"),
            "---\nuuid: \"u-evt\"\nname: demo-evt\nversion: \"1.0.0\"\nevent_type: Demo_Evt\nevent_family: domain\nhash_signature: sha256:0000\n---\n\n# Demo\n",
        )
        .unwrap();
        let err_evt = run_event_forge(
            &dir,
            &json!({"event_name": "demo-evt", "event_family": "domain", "operation": "update"}),
        )
        .unwrap_err();
        assert!(err_evt.contains("sin campo de mutación reconocido"), "{err_evt}");

        fs::write(
            dir.join("SddIA/suites/demo-suite.md"),
            "---\nuuid: \"u-suite\"\nname: demo-suite\nversion: \"1.0.0\"\nhash_signature: sha256:0000\n---\n\n# Demo\n",
        )
        .unwrap();
        let err_suite = run_suite_forge(
            &dir,
            &json!({"suite_name": "demo-suite", "operation": "update"}),
        )
        .unwrap_err();
        assert!(err_suite.contains("sin campo de mutación reconocido"), "{err_suite}");

        fs::write(
            dir.join("SddIA/tools/demo-tool.md"),
            "---\nuuid: \"u-tool\"\nname: demo-tool\nversion: \"1.0.0\"\nhash_signature: sha256:0000\n---\n\n# Demo\n",
        )
        .unwrap();
        let err_tool = run_tool_forge(
            &dir,
            &json!({"tool_name": "demo-tool", "operation": "update"}),
        )
        .unwrap_err();
        assert!(err_tool.contains("sin parche reconocido"), "{err_tool}");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn meta_contract_update_via_markdown_body_replacements() {
        let _g = crate::engine::eda_port::test_lab::ParallelLabGuard::acquire();
        let td = tempfile::tempdir().unwrap();
        let dir = td.path().to_path_buf();
        fs::create_dir_all(dir.join("SddIA/events")).unwrap();
        fs::create_dir_all(dir.join("SddIA/process")).unwrap();
        fs::create_dir_all(dir.join("SddIA/norms")).unwrap();

        fs::write(
            dir.join("SddIA/events/events-contract.md"),
            "---\ncontract_version: \"2.0.0\"\nentity_type: \"event\"\n---\n\n# Eventos\n\nTexto original.\n",
        )
        .unwrap();
        fs::write(
            dir.join("SddIA/process/process-contract.md"),
            "---\ncontract_version: \"1.5.0\"\nentity_type: \"process\"\n---\n\n# Procesos\n\nRegla vieja.\n",
        )
        .unwrap();
        fs::write(
            dir.join("SddIA/norms/knowledge-contract.md"),
            "---\ncontract_version: \"1.0.0\"\nentity_type: \"norm\"\n---\n\n# Knowledge\n\nBase.\n",
        )
        .unwrap();

        // events-contract sin event_family y usando alias operation
        let ev = materialize_by_inputs(
            &dir,
            &json!({
                "entity_class": "event",
                "event_name": "events-contract",
                "operation": "update",
                "markdown_body_replacements": [{"from": "Texto original.", "to": "Texto actualizado."}],
            }),
        )
        .expect("events-contract update");
        assert_eq!(ev["skip_domain_seal"], json!(true));
        assert_ne!(ev["handoff_hash_signature_old"], ev["handoff_hash_signature_new"]);
        assert!(fs::read_to_string(dir.join("SddIA/events/events-contract.md"))
            .unwrap()
            .contains("Texto actualizado."));

        // process-contract
        let pr = materialize_by_inputs(
            &dir,
            &json!({
                "entity_class": "process",
                "process_name": "process-contract",
                "lifecycle_operation": "update",
                "markdown_body_replacements": [{"from": "Regla vieja.", "to": "Regla nueva."}],
            }),
        )
        .expect("process-contract update");
        assert_eq!(pr["skip_domain_seal"], json!(true));
        assert_ne!(pr["handoff_hash_signature_old"], pr["handoff_hash_signature_new"]);
        assert!(fs::read_to_string(dir.join("SddIA/process/process-contract.md"))
            .unwrap()
            .contains("Regla nueva."));

        // knowledge-contract
        let kn = materialize_by_inputs(
            &dir,
            &json!({
                "entity_class": "norm",
                "tactical_norm_name": "knowledge-contract",
                "lifecycle_operation": "update",
                "markdown_body_replacements": [{"from": "Base.", "to": "Base v2."}],
            }),
        )
        .expect("knowledge-contract update");
        assert_eq!(kn["skip_domain_seal"], json!(true));
        assert_ne!(kn["handoff_hash_signature_old"], kn["handoff_hash_signature_new"]);

        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
/// Regresiones AUT-131 (KA-FORGE-1..5).
mod aut131_forge_rollback_tests {
    use super::*;

    const ACTION: &str = "---\nuuid: \"11111111-1111-4111-8111-111111111111\"\nname: \"demo\"\nversion: \"1.0.0\"\ncontract: \"actions-contract v1.3.0\"\ncontext: \"filesystem-ops\"\ncapabilities:\n  - \"demo_cap\"\ninputs:\n  - \"path\": \"Ruta objetivo\"\noutputs: []\nhash_signature: \"sha256:00\"\n---\n\n## Propósito\n\nPurga demo.\n\n## Límites\n\nSolo /tmp.\n";

    const INDEX: &str = "## Catálogo\n\n| Name | UUID | Versión | Context | Descripción | Capabilities |\n|------|------|---------|---------|-------------|--------------|\n| demo | `11111111-1111-4111-8111-111111111111` | 1.0.0 | filesystem-ops | Purga demo. | `demo_cap` |\n\n## Integridad (última pasada)\n\nok\n";

    fn action_repo() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("SddIA/actions");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("demo.md"), ACTION).unwrap();
        fs::write(dir.join("index.md"), INDEX).unwrap();
        tmp
    }

    #[test]
    fn resolve_meta_contract_path_via_cumulo_contracts_basename() {
        let td = tempfile::tempdir().unwrap();
        let dir = td.path().to_path_buf();
        let nested = dir.join("SddIA/library/norms/capability-contracts");
        fs::create_dir_all(&nested).unwrap();
        fs::create_dir_all(dir.join("SddIA/core")).unwrap();
        let contract_rel = "SddIA/library/norms/capability-contracts/capability-contracts-contract.md";
        fs::write(
            dir.join(contract_rel),
            "---\nname: \"capability-contracts-contract\"\nversion: \"1.0.0\"\nnature: \"contract\"\n---\n\n# Contrato\n\nactualmente `2.0.0`.\n",
        )
        .unwrap();
        fs::write(
            dir.join("SddIA/core/cumulo.paths.json"),
            serde_json::json!({
                "contracts": {
                    "capability_contracts": contract_rel
                }
            })
            .to_string(),
        )
        .unwrap();

        let resolved = resolve_meta_contract_path(&dir, Some("norms"), "capability-contracts-contract")
            .expect("nested meta-contract via cumulo contracts.*");
        assert_eq!(resolved, dir.join(contract_rel));

        let out = update_meta_contract_artifact(
            &dir,
            Some("norms"),
            "capability-contracts-contract",
            &json!({
                "markdown_body_replacements": [
                    {"from": "actualmente `2.0.0`", "to": "actualmente `2.1.0`"}
                ]
            }),
            None,
        )
        .expect("nested meta-contract update");
        assert_ne!(out["handoff_hash_signature_old"], out["handoff_hash_signature_new"]);
        let body = fs::read_to_string(dir.join(contract_rel)).unwrap();
        assert!(body.contains("actualmente `2.1.0`"), "{body}");
    }


    #[test]
    fn action_update_anemic_body_rolls_back_file_and_index() {
        let tmp = action_repo();
        let err = run_action_forge(
            tmp.path(),
            &json!({"action_name": "demo", "lifecycle_operation": "update", "action_body": "TODO"}),
        )
        .unwrap_err();
        assert!(err.contains("anti-anemia"), "{err}");
        let dir = tmp.path().join("SddIA/actions");
        assert_eq!(fs::read_to_string(dir.join("demo.md")).unwrap(), ACTION);
        assert_eq!(fs::read_to_string(dir.join("index.md")).unwrap(), INDEX);
    }

    #[test]
    fn action_update_preserves_contract_and_index_tail() {
        let tmp = action_repo();
        let out = run_action_forge(
            tmp.path(),
            &json!({
                "action_name": "demo",
                "lifecycle_operation": "update",
                "action_body": "## Propósito\n\nPurga demo revisada.\n\n## Límites\n\nSolo /tmp.",
            }),
        )
        .unwrap();
        assert_eq!(out["handoff_version"], "1.0.1");
        let dir = tmp.path().join("SddIA/actions");
        let text = fs::read_to_string(dir.join("demo.md")).unwrap();
        assert!(text.contains("context: \"filesystem-ops\""));
        assert!(text.contains("contract: \"actions-contract v1.3.0\""));
        assert!(text.contains("  - \"path\": \"Ruta objetivo\""));
        let idx = fs::read_to_string(dir.join("index.md")).unwrap();
        assert!(idx.contains("| demo | `11111111-1111-4111-8111-111111111111` | 1.0.1 | filesystem-ops | Purga demo revisada. | `demo_cap` |"), "{idx}");
        assert!(idx.ends_with("## Integridad (última pasada)\n\nok\n"), "{idx}");
    }

    #[test]
    fn action_update_tolerates_only_preexisting_uuid_not_v4() {
        let tmp = action_repo();
        let path = tmp.path().join("SddIA/actions/demo.md");
        fs::write(&path, ACTION.replace("11111111-1111-4111-8111-111111111111", "d4e5f6a7-b8c9-4d0e-1f2a-3b4c5d6e7f8a")).unwrap();
        let out = run_action_forge(
            tmp.path(),
            &json!({
                "action_name": "demo",
                "lifecycle_operation": "update",
                "action_body": "## Propósito\n\nPurga demo.\n\n## Límites\n\nSolo /tmp.",
            }),
        )
        .unwrap();
        assert_eq!(out["anemia_warnings"][0]["code"], "UUID_NOT_V4");
    }

    const SUITE: &str = "---\nuuid: \"22222222-2222-4222-8222-222222222222\"\nname: \"demo-suite\"\nversion: \"1.0.0\"\nexecution_strategy: \"run_all\"\nhash_signature: \"sha256:00\"\n---\n\n## Propósito\n\nSuite demo.\n\n## Estrategia\n\nrun_all.\n";

    #[test]
    fn suite_update_applies_yaml_and_body_together() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("SddIA/suites");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("demo-suite.md"), SUITE).unwrap();
        run_suite_forge(
            tmp.path(),
            &json!({
                "suite_name": "demo-suite",
                "lifecycle_operation": "update",
                "artifact_yaml_replacements": [{"from": "run_all\"", "to": "fail_fast\""}],
                "markdown_body_replacements": [{"from": "run_all.", "to": "fail_fast."}],
            }),
        )
        .unwrap();
        let text = fs::read_to_string(dir.join("demo-suite.md")).unwrap();
        assert!(text.contains("execution_strategy: \"fail_fast\""), "{text}");
        assert!(text.contains("## Estrategia\n\nfail_fast."), "{text}");
        assert!(!text.contains("sha256:00"));
    }

    #[test]
    fn suite_update_failing_body_rolls_back_yaml() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("SddIA/suites");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("demo-suite.md"), SUITE).unwrap();
        let err = run_suite_forge(
            tmp.path(),
            &json!({
                "suite_name": "demo-suite",
                "lifecycle_operation": "update",
                "artifact_yaml_replacements": [{"from": "run_all\"", "to": "fail_fast\""}],
                "markdown_body_replacements": [{"from": "inexistente", "to": "x"}],
            }),
        )
        .unwrap_err();
        assert!(err.contains("no encontrado"), "{err}");
        assert_eq!(fs::read_to_string(dir.join("demo-suite.md")).unwrap(), SUITE);
    }

    fn copy_repo_cumulo_and_eda(repo: &Path, old: &str) {
        let core = repo.join("SddIA/core");
        fs::create_dir_all(&core).unwrap();
        let roots_json: Value = json!([]);
        let cfg = json!({
            "version": "1.6.0",
            "directories": {
                "process": "SddIA/process",
                "process_domain_roots": roots_json
            }
        });
        fs::write(
            core.join("cumulo.paths.json"),
            serde_json::to_string_pretty(&cfg).unwrap(),
        )
        .unwrap();
        fs::write(
            core.join("eda-coverage.json"),
            format!(
                "{{\"version\":\"1.0.0\",\"coverage_matrix\":{{\"{old}\":{{\"is_covered\":true,\"last_hash\":\"sha256:ab\"}}}}}}"
            ),
        )
        .unwrap();
    }

    #[test]
    fn process_forge_entity_uuid_migrate_syncs_index_and_coverage() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let old = "d4e5f6a7-b8c9-4012-d3e4-f5a6b7c8d9e0";
        let new = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
        let process_dir = repo.join("SddIA/process");
        fs::create_dir_all(&process_dir).unwrap();
        fs::write(
            process_dir.join("demo-process.md"),
            format!(
                "---\nname: \"demo-process\"\nuuid: \"{old}\"\nversion: \"1.0.0\"\ncontract: process-contract v1.4.0\ncontext: ecosystem-evolution\nhash_signature: sha256:00\nphases: []\n---\n\n# demo-process\n"
            ),
        )
        .unwrap();
        fs::write(
            process_dir.join("index.md"),
            format!(
                "| Name | UUID | Versión | Context | Aliases | Descripción |\n|------|------|---------|---------|---------|-------------|\n| demo-process | `{old}` | 1.0.0 | ecosystem-evolution | — | Demo. |\n"
            ),
        )
        .unwrap();
        copy_repo_cumulo_and_eda(repo, old);
        let out = run_process_forge(
            repo,
            &json!({
                "process_name": "demo-process",
                "lifecycle_operation": "update",
                "entity_uuid_migrate": new,
            }),
        )
        .expect("migrate process");
        assert_eq!(out["handoff_entity_uuid"], json!(new));
        let idx = fs::read_to_string(process_dir.join("index.md")).unwrap();
        assert!(idx.contains(new));
        let cov: Value =
            serde_json::from_str(&fs::read_to_string(repo.join("SddIA/core/eda-coverage.json")).unwrap())
                .unwrap();
        assert!(cov["coverage_matrix"].get(new).is_some());
        assert!(cov["coverage_matrix"].get(old).is_none());
    }

    #[test]
    fn agent_forge_entity_uuid_migrate_syncs_index_and_coverage() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let old = "e1f2a3b4-c5d6-7e8f-9a0b-1c2d3e4f5a6b";
        let new = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
        let agents = repo.join("SddIA/agents");
        fs::create_dir_all(&agents).unwrap();
        fs::write(
            agents.join("demo-agent.md"),
            format!(
                "---\nuuid: \"{old}\"\nname: demo-agent\nversion: \"1.0.0\"\nhash_signature: sha256:00\n---\n\n# demo-agent\n"
            ),
        )
        .unwrap();
        fs::write(
            agents.join("index.md"),
            format!(
                "| Archivo fuente | uuid | name | version | contract | Allowed policies | Cognitive role |\n|----------------|------|------|---------|----------|------------------|------------------|\n| `demo-agent.md` | `{old}` | demo-agent | 1.0.0 | agents-contract v1.0.0 | `ecosystem-evolution` | Demo |\n"
            ),
        )
        .unwrap();
        copy_repo_cumulo_and_eda(repo, old);
        let out = run_agent_forge(
            repo,
            &json!({
                "agent_name": "demo-agent",
                "lifecycle_operation": "update",
                "entity_uuid_migrate": new,
            }),
        )
        .expect("migrate agent");
        assert_eq!(out["handoff_entity_uuid"], json!(new));
        let idx = fs::read_to_string(agents.join("index.md")).unwrap();
        assert!(idx.contains(new));
    }

    #[test]
    fn event_forge_entity_uuid_migrate_syncs_index_and_coverage() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let domain = "SddIA/events/domain";
        fs::create_dir_all(repo.join(domain)).unwrap();
        let old = "a6b7c8d9-e0f1-4a2b-c3d4-e5f6a7b8c9d0";
        let new = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
        fs::write(
            repo.join(domain).join("demo-event.md"),
            format!(
                "---\nuuid: \"{old}\"\nname: demo-event\nversion: \"1.0.0\"\nhash_signature: sha256:00\n---\n\n# demo-event\n"
            ),
        )
        .unwrap();
        fs::write(
            repo.join(domain).join("index.md"),
            format!(
                "| Archivo fuente | uuid | name | event_type | version | contract | context | Capabilities |\n|----------------|------|------|------------|---------|----------|---------|--------------|\n| `demo-event.md` | `{old}` | demo-event | Domain | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | — |\n"
            ),
        )
        .unwrap();
        copy_repo_cumulo_and_eda(repo, old);
        let out = run_event_forge(
            repo,
            &json!({
                "entity_class": "event",
                "event_name": "demo-event",
                "event_family": "domain",
                "lifecycle_operation": "update",
                "entity_uuid_migrate": new,
            }),
        )
        .expect("migrate event");
        assert_eq!(out["handoff_entity_uuid"], json!(new));
        let idx = fs::read_to_string(repo.join(domain).join("index.md")).unwrap();
        assert!(idx.contains(new));
    }

    #[test]
    fn suite_forge_migrate_rolls_back_artifact_on_index_sync_failure() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let dir = repo.join("SddIA/suites");
        fs::create_dir_all(&dir).unwrap();
        let old = "c3d4e5f6-a7b8-4901-c123-456789abcdef";
        fs::write(
            dir.join("orphan-suite.md"),
            format!(
                "---\nuuid: \"{old}\"\nname: orphan-suite\nversion: \"1.0.0\"\nhash_signature: sha256:00\n---\n\n# orphan-suite\n"
            ),
        )
        .unwrap();
        fs::write(
            dir.join("index.md"),
            "| Archivo | uuid | name | version | execution_strategy | node_count | Descripción |\n|---------|------|------|---------|-------------------|------------|-------------|\n",
        )
        .unwrap();
        copy_repo_cumulo_and_eda(repo, old);
        let before = fs::read_to_string(dir.join("orphan-suite.md")).unwrap();
        let err = run_suite_forge(
            repo,
            &json!({
                "suite_name": "orphan-suite",
                "lifecycle_operation": "update",
                "entity_uuid_migrate": "f47ac10b-58cc-4372-a567-0e02b2c3d479",
            }),
        )
        .unwrap_err();
        assert!(err.contains("sync_index_entity_uuid") || err.contains("sin fila"), "{err}");
        assert_eq!(fs::read_to_string(dir.join("orphan-suite.md")).unwrap(), before);
    }

    #[test]
    fn suite_forge_entity_uuid_migrate_syncs_index_and_coverage() {
        let tmp = tempfile::tempdir().unwrap();
        let repo = tmp.path();
        let dir = repo.join("SddIA/suites");
        fs::create_dir_all(&dir).unwrap();
        let core = repo.join("SddIA/core");
        fs::create_dir_all(&core).unwrap();
        fs::copy(
            crate::core::repo::find_repo_root()
                .expect("repo")
                .join("SddIA/core/cumulo.paths.json"),
            core.join("cumulo.paths.json"),
        )
        .unwrap();
        let old = "c3d4e5f6-a7b8-4901-c123-456789abcdef";
        let new = "f47ac10b-58cc-4372-a567-0e02b2c3d479";
        fs::write(
            dir.join("fail-fast-lab.md"),
            format!(
                "---\nuuid: \"{old}\"\nname: fail-fast-lab\nversion: \"1.0.0\"\ncontract: suites-contract v1.0.0\ncontext:\n- chaos-engineering\nhash_signature: sha256:00\nexecution_strategy: fail_fast\natomic_nodes: []\n---\n\n# fail-fast-lab\n"
            ),
        )
        .unwrap();
        fs::write(
            dir.join("index.md"),
            format!(
                "| Archivo | uuid | name | version | execution_strategy | node_count | Descripción |\n|---------|------|------|---------|-------------------|------------|-------------|\n| `fail-fast-lab.md` | `{old}` | fail-fast-lab | 1.0.0 | fail_fast | 2 | Lab. |\n"
            ),
        )
        .unwrap();
        fs::write(
            core.join("eda-coverage.json"),
            format!(
                "{{\"version\":\"1.0.0\",\"coverage_matrix\":{{\"{old}\":{{\"is_covered\":true,\"last_hash\":\"sha256:ab\"}}}}}}"
            ),
        )
        .unwrap();
        let out = run_suite_forge(
            repo,
            &json!({
                "suite_name": "fail-fast-lab",
                "lifecycle_operation": "update",
                "entity_uuid_migrate": new,
            }),
        )
        .expect("migrate suite");
        assert_eq!(out["handoff_entity_uuid"], json!(new));
        let idx = fs::read_to_string(dir.join("index.md")).unwrap();
        assert!(idx.contains(new));
        let cov: Value =
            serde_json::from_str(&fs::read_to_string(core.join("eda-coverage.json")).unwrap())
                .unwrap();
        assert!(cov["coverage_matrix"].get(new).is_some());
        assert!(cov["coverage_matrix"].get(old).is_none());
    }

    const AGENT: &str = "---\nuuid: \"33333333-3333-4333-8333-333333333333\"\nname: \"demo-agent\"\nversion: \"1.0.0\"\nrole: \"x\"\nhash_signature: \"sha256:00\"\n---\n\n## Rol\n\nDemo.\n\n## Políticas\n\nNinguna.\n";

    fn agent_repo() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("SddIA/agents");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("demo-agent.md"), AGENT).unwrap();
        fs::write(dir.join("index.md"), "| name |\n|---|\n| demo-agent |\n").unwrap();
        tmp
    }

    #[test]
    fn agent_update_yaml_only_refreshes_hash() {
        let tmp = agent_repo();
        let out = run_agent_forge(
            tmp.path(),
            &json!({
                "agent_name": "demo-agent",
                "lifecycle_operation": "update",
                "artifact_yaml_replacements": [{"from": "role: \"x\"", "to": "role: \"y\""}],
            }),
        )
        .unwrap();
        let text = fs::read_to_string(tmp.path().join("SddIA/agents/demo-agent.md")).unwrap();
        assert!(text.contains("role: \"y\""));
        assert!(!text.contains("sha256:00"));
        assert_eq!(out["handoff_hash_signature_old"], "sha256:00");
    }

    #[test]
    fn agent_update_failure_restores_agent() {
        let tmp = agent_repo();
        let err = run_agent_forge(
            tmp.path(),
            &json!({
                "agent_name": "demo-agent",
                "lifecycle_operation": "update",
                "artifact_yaml_replacements": [{"from": "role: \"x\"", "to": "role: \"y\""}],
                "markdown_body_replacements": [{"from": "inexistente", "to": "x"}],
            }),
        )
        .unwrap_err();
        assert!(err.contains("no encontrado"), "{err}");
        assert_eq!(
            fs::read_to_string(tmp.path().join("SddIA/agents/demo-agent.md")).unwrap(),
            AGENT
        );
    }
}
