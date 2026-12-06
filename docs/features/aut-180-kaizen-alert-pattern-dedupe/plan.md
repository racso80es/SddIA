---
feature_name: aut-180-kaizen-alert-pattern-dedupe
created: "2026-12-06"
process: feature
purpose: Blueprint de ejecución — dedupe estable missing_validation_post_fix, reincidencia Linear y contrapresión WIP
phases:
  - id: ola0-red-oracles-and-hermetic-baseline
    status: done
  - id: ecst-cumulo-contract-align
    status: done
  - id: hash-canon-and-materialize-core
    status: done
  - id: list-pagination-wip-recurrence
    status: done
  - id: tests-gates-close
    status: done
branch_name: feat/aut-180-kaizen-alert-pattern-dedupe
persist_ref: docs/features/aut-180-kaizen-alert-pattern-dedupe
tracker_ref: AUT-180
document_id: PBI-CORE-KAIZEN-ALERT-PATTERN-DEDUPE
related:
  - AUT-165
  - AUT-178
execution_id: "688a8b8e-7410-4a73-9347-512771c674d7"
refinement_execution_id: "52bdb82c-cf96-498a-b48f-675ef81e6e4c"
agent: dedalo
phase: diseno-blueprint
status: done
norm_ref: features-documentation-pattern
---

# Plan — aut-180-kaizen-alert-pattern-dedupe (`AUT-180`)

Blueprint alineado a `spec.md` y laudos `L-KIND`..`L-SCOPE`. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

## Fases declarativas

```yaml
phases:
  - id: ola0-red-oracles-and-hermetic-baseline
    name: "Ola 0 — baseline hermético y oráculos en rojo"
    status: done
    intent: "Registrar evidencia skill:git-manager; capturar fallo esperado AC-HASH..AC-TESTS en oracle-red.log (hash con review_id; rama Linear sin comment/WIP; ECST sin campos post-fix) antes de genoma productivo."
    delegates_to: ["agent:tekton", "tool:sddia-qa"]
  - id: ecst-cumulo-contract-align
    name: "Contrato ECST + mandato Cúmulo"
    status: done
    intent: "Bump kaizen-alert-required.md 1.2.0: REQUIRED validation_layer/target_module/source_tracker_ref para missing_validation_post_fix; actualizar cumulo.instructions.json MANDATO KAIZEN_ALERT_REQUIRED; índice/event docs si aplica; fan-out sin cambio."
    delegates_to: ["agent:tekton", "agent:cumulo"]
  - id: hash-canon-and-materialize-core
    name: "Normalización canónica + hash8 estable + match legado"
    status: done
    intent: "canonical_target_module + hash8(alert_kind|validation_layer|canonical_target_module); match dual estable/legado; cuerpo estructurado; tests AC-CANON/AC-HASH/AC-LEGACY unitarios en materialize_kaizen_alert_doc."
    delegates_to: ["agent:tekton"]
  - id: list-pagination-wip-recurrence
    name: "Paginación list_issues + reincidencia + WIP"
    status: done
    intent: "Bucle after/page_info en caller; create_comment + update_issue_description occurrence_count; tope WIP default 10 + config opcional; outcomes created|recurrence|wip_saturated no bloqueantes."
    delegates_to: ["agent:tekton"]
  - id: tests-gates-close
    name: "Suite verde + gates + cierre documental"
    status: done
    intent: "AC-REINC/AC-WIP/AC-LIST verdes en lab mock; KA-TOR-01 limpia; DA-2 = 0; implementation/execution; Argos validacion; Git skill:git-manager; sin semillas docs/todos/ desde Tekton."
    delegates_to: ["agent:tekton", "agent:argos"]
```

## Tabla de tareas

| Tarea | Alcance | ACs |
|-------|---------|-----|
| **T0 (Ola 0)** | Baseline hermético; probar/documentar: `kaizen_alert_doc_hash` depende de `review_id`; rama Linear L194-242 sin `create_comment`/WIP; ECST sin campos post-fix; capturar rojo → `oracle-red.log` **antes** de forja. | AC-HASH..AC-ECST (rojo) |
| **T1** | `kaizen-alert-required.md` v1.2.0 + tabla REQUIRED condicional; `cumulo.instructions.json` mandato discriminado por kind; nota en suscripción intent si hace falta (sin cambiar fan-out). | AC-ECST |
| **T2** | `canonical_target_module` + `kaizen_alert_pattern_hash` (nombre interno libre); wire en `run` para kind post-fix; match legado; cuerpo tabla; tests refine_item file↔dir. | AC-CANON, AC-HASH, AC-LEGACY |
| **T3** | Paginación `list_issues`; filtro abiertos; `create_comment` reincidencia; `occurrence_count++` vía `update_issue_description`; WIP config + `wip_saturated`; outcomes JSON. | AC-REINC, AC-WIP, AC-LIST |
| **T4** | Suite completa verde; gates `KA-TOR-01` / DA-2; `implementation.md` / `execution.md`; Argos `validacion.md`; commits `skill:git-manager`; **no** escribir `docs/todos/` desde Tekton/Argos. | AC-TESTS, AC-ECST, métricas |

## Oráculos por ola

| Momento | Comando / prueba | Expectativa |
|---------|------------------|-----------|
| Ola 0 (rojo) | Assert hash cambia con `review_id`; grep ausencia recurrence/WIP en materialize Linear path; ECST sin `validation_layer` REQUIRED | fallo documentado → `oracle-red.log` |
| Post T1 | Diff Clase + mandato Cúmulo | campos post-fix documentados |
| Post T2 | `cargo test -p execute-process --lib` (filtros materialize/canon) | AC-CANON/HASH/LEGACY verdes |
| Post T3 | Lab Linear mock multi-página + recurrence + WIP | AC-REINC/WIP/LIST verdes |
| Post T4 | Suite + `KA-TOR-01` + DA-2 | 0 violaciones; `validacion.md` ok |

## Orden y dependencias

```text
T0 → T1 → T2 → T3 → T4
```

- `T1` puede ir en paralelo con inicio de `T2` si los nombres de campos están fijados en `spec.md`; integrar antes de T3.
- `T3` depende de `hash8` estable + parse de cuerpo.
- `T4` solo tras T3 verde.
- Related: **AUT-165** (no-Linear) y **AUT-178** (contexto post-fix) — no bloquean forja; no mutar fan-out de fricción.

## Invariantes de ejecución

- Materialización de artefactos del piloto **solo** vía MCP `sddia-workspace-server` / cápsulas autorizadas.
- Git exclusivamente `skill:git-manager` (sin bypass raw destructivo).
- KM / `docs/todos/`: solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- No reabrir `L-KIND`..`L-SCOPE`.
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Saturación WIP **nunca** tumba el suscriptor (`success` + `wip_saturated`).
- Page size del adaptador puede seguir clamp 20; cobertura = bucle de paginación en caller.
- No rediseñar `Kaizen_Friction_Cluster_Detected` / AUT-165.
