---
feature_name: aut-184-forge-pbi-preflight-dryrun
created: "2026-12-06"
process: feature
purpose: Materialización Tekton — preflight determinista + dry_run en forge-pbi (AUT-184)
branch_name: feat/aut-184-forge-pbi-preflight-dryrun
persist_ref: docs/features/aut-184-forge-pbi-preflight-dryrun
tracker_ref: AUT-184
document_id: PBI-CORE-FORGE-PBI-PREFLIGHT-DRYRUN
execution_id: "ba6fa5b0-ab5a-46ff-8151-d01d9f613d6a"
agent: tekton
phase: Ejecución
status: implemented
norm_ref: features-documentation-pattern
---

# Implementation — aut-184-forge-pbi-preflight-dryrun (`AUT-184`)

## Resumen

Preflight mecánico (`0` tokens LLM) en `forge-pbi` antes de `create_issue`, más modo `dry_run` con DTO diagnóstico. DoR reutilizado vía `pub(crate) mod dor`.

## Cambios

| Path | Cambio |
|------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/mod.rs` | `pub(crate) mod dor;` |
| `SddIA/engine/execute-process/src/engine/handlers/forge_pbi/mod.rs` | Módulo directorio; wire `dry_run` + `run_forge_preflight` antes de `tracker_registration_phase`; vacunas AC-3 / bloqueo AC-1; fixtures DoR en tests legacy |
| `SddIA/engine/execute-process/src/engine/handlers/forge_pbi/preflight.rs` | `run_forge_preflight`, YAML dup, DA-2 sin lookbehind, catálogo Fase 1, efímeros N/N, `parse_dry_run`, tests AC-1/AC-2/AC-4 |
| `SddIA/library/codexes/codex-software-engineering/process/forge-pbi.md` | v1.0.3 + input `dry_run` + outputs de diagnóstico |
| `docs/features/aut-184-forge-pbi-preflight-dryrun/oracle-red.log` | Ola 0 rojo documentado |

## Orden de gates en `run`

1. Inputs mínimos + título + `find_prior_forge`
2. Compose draft markdown
3. `parse_dry_run` / `resolve_forge_item_type` / `run_forge_preflight`
4. `dry_run=true` → envelope DTO (`ok`,`errors`,`warnings`,`duplicate_matches`,`create_issue_invoked=false`) — **return**
5. Errores preflight sin prior → fallo sin `create_issue`
6. Else flujo actual (idempotent-reuse o `tracker_registration_phase`)

## DTO diagnóstico

```json
{
  "ok": false,
  "errors": [{"code": "DOR_GAP:Fricción", "message": "…"}],
  "warnings": [],
  "duplicate_matches": [],
  "create_issue_invoked": false,
  "dry_run": true
}
```

## Fuera de alcance (respetado)

- Semántica de talla / Mayeuta-Tormentosa
- Comportamiento `refine-item` salvo visibilidad `dor`
- Renderizador Linear / nuevos eventos EDA
