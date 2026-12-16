---
feature_name: aut-273
created: "2026-12-16"
process: bug-fix
branch_name: fix/aut-273
persist_ref: docs/fixes/aut-273
execution_id: "c59ee630-6b4d-4ce9-b143-0aedc7ec7493"
---

# Objetivos — aut-273

## Misión

Ceguera de KA-TOR-01: verify-compiled-capsules (check_binary_freshness) y sddia-runtime-parity (LIVE_ORGANS) no marcan stale en binarios consumidores cuando cambia una libreria local del workspace fuera de LIVE_ORGANS. Cierre: recolector generico de fuentes transitivas reutilizando collect_bundle_source_files; frescura por testigo .sha256 o mtime para todos los crates descubiertos; test unitario s

## Alcance (manifiesto)

Inicialización de contexto vía orquestador nativo `execute-process` (laboratorio).

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Jerarquía: Acción → Agente → Skill → Tools.
