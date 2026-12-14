---
feature_name: aut-247-telemetry-cluster-filename-128
created: "2026-12-14"
process: bug-fix
branch_name: fix/aut-247-telemetry-cluster-filename-128
persist_ref: docs/fixes/aut-247-telemetry-cluster-filename-128
tracker_ref: AUT-247
execution_id: "03e86dba-5459-4e56-976d-d0e8b355536c"
---

# Objetivos — aut-247-telemetry-cluster-filename-128

## Misión

AUT-247 (BLINDAJE, S): En ecryptfs f_namemax=143 los nombres de atestación bajo .SddIA/telemetry/clusters/ deben acotarse a <=128 bytes (incl. .json y .json.tmp). Reducir MAX_FILENAME_BYTES en sddia-telemetry-rollup friction_dedupe_fs; exponer stem_for_dedupe_key público; reutilizar en execute-process write_cluster_attestation. Tests <=128 B; telemetry-session-close --date 2026-12-13 sin os error

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
