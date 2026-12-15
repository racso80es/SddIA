---
feature_name: aut-267-qa-attestation-author
created: "2026-12-15"
process: bug-fix
phase: design
branch_name: fix/aut-267-qa-attestation-author
persist_ref: docs/fixes/aut-267-qa-attestation-author
tracker_ref: AUT-267
document_id: PBI-FIX-QA-ATTESTATION-AUTHOR
execution_id: "4f0c84a0-f7fe-4bbe-bd6b-6121e03f9d70"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
project_slug: core
related:
  - AUT-136
  - AUT-134
  - AUT-182
  - AUT-146
---

# Spec — AUT-267: `qa-attestation/1.0` emite `author` no-null

Entrada: `objectives.md` + semilla orquestador. Esfuerzo **S / BLINDAJE**. Se emite también `plan.md` (blueprint 2 olas) porque hay **fix productivo** en el emisor + **vacunas de contrato** en `execute-process`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / contraste `qa_attestation.rs` + `resolve_accept_pr_author` |
| Semilla orquestador | OK — author null; talla S; `project_slug` core; tracker AUT-267 |
| Código vivo `qa_attestation.rs` (`try_write_from_ppr`) | OK — JSON emitido **sin** clave `author` junto a `SCHEMA` |
| Código vivo `pull_request_review.rs` (`resolve_accept_pr_author`) | OK — SSOT contractual accept-pr v2.0.0; **no** cableado al emisor de atestación |
| `validate_attestation_value` | OK — no exige `author` hoy (gate accept-pr sigue por schema/verdict/issuer/tree/ttl/profile/execution_id) |
| Corrida `cargo test -p execute-process` en esta sesión Dedalo | **No materializada** — aduana MCP no expone `cargo` aquí; oráculos en Ejecución (Tekton) |

## Problema

Los documentos `qa-attestation/1.0` materializados bajo `.SddIA/proofs/qa-attestations/` carecen de `author` (o el consumidor ve `null` al indexar `doc["author"]`). Impacto: telemetría / handoff / auditoría sin autor contractual; asimetría con `accept-pr`, que sí resuelve `author` vía `resolve_accept_pr_author`.

## Reproducción (locked)

```text
# Camino unitario (TempDir + try_write_from_ppr feliz):
# Tras write, el JSON no contiene "author" o Index → Null.
# Contraste código:
#   try_write_from_ppr → json!({ "schema": SCHEMA, … })  // sin author
#   resolve_accept_pr_author(inputs, state)              // existe, no usado en emit
```

T0 (Tekton): test rojo de contrato que aserte `author` string no vacío en el JSON escrito, **antes** o en la misma ola que el cableado (rojo-primero preferido).

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| Emisor | `qa_attestation::try_write_from_ppr` construye el doc con `schema`, `branch`, `head_sha`, `tree_sha`, `verdict`, `qa_profile`, `issued_at`, `ttl_secs`, `correlation_id`, `execution_id`, `issuer_process` — **omite `author`**. |
| Efecto JSON | Ausencia de clave ⇒ `doc["author"]` en `serde_json::Value` es `Null` (Index); consumidores reportan `author: null`. |
| SSOT existente | `pull_request_review::resolve_accept_pr_author` ya resuelve `inputs.author` → `state.author` → `inputs/state.emitter_agent` → default `"integration-operator"` (nunca vacío). Usado en `handoff_accept_pr`, **no** en el emisor. |
| Validación | `validate_attestation_value` no lee `author`; el bug es de **emisión/contrato del documento**, no del gate tree_sha. |

```text
PPR F5 promote OK
  → maybe_emit → try_write_from_ppr
       → json!({ schema, …, issuer_process })  // sin author
  → proofs/qa-attestations/<slug>.json
  → consumidor Index["author"] → Null
```

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Cablear SSOT: en `try_write_from_ppr`, `author = resolve_accept_pr_author(inputs, state)` e incluir `"author": author` en el JSON junto a `SCHEMA`. No duplicar cascada. |
| **D2** | **Nunca** emitir `null` ni string vacío: el resolver ya garantiza default `integration-operator`. |
| **D3** | No endurecer el gate accept-pr exigiendo `author` en `validate_attestation_value` en esta talla S (compat con atestaciones in-flight sin campo). El contrato se cierra en **emisión** + tests de write. |
| **D4** | Vacunas de contrato/no-regresión en `qa_attestation` (y opcionalmente assert en camino feliz existente): preferencia `inputs.author`, fallback `emitter_agent`, default `integration-operator`; JSON parseado con `as_str()` Some no vacío. |
| **D5** | Actualizar fixtures `sample_doc` / writes de test solo si hace falta claridad; no romper KA-PPR / AUT-182. |
| **D6** | KM: Tekton/Argos **no** escriben `docs/todos/`; Git solo `skill:git-manager`; no editar `_agent_handoff.md`. |

## Solución

### L1 — Emisión con `author` (AC-1)

En `try_write_from_ppr`, tras resolver `execution_id` / antes del `json!`:

```text
let author = super::pull_request_review::resolve_accept_pr_author(inputs, state);
let doc = json!({
  "schema": SCHEMA,
  …campos actuales…
  "issuer_process": ISSUER_PROCESS,
  "author": author,
});
```

- `resolve_accept_pr_author` ya es `pub(crate)`; el módulo ya depende de `pull_request_review` (`ppr_prior_phases_clear`).
- No cambiar firma pública de `try_write_from_ppr`.

### L2 — Vacunas de contrato (AC-2, AC-3)

| ID | Caso | Expectativa |
|----|------|-------------|
| T1 | Camino feliz `try_write` + `inputs.author="racso"` | JSON `author == "racso"` (string, no null) |
| T2 | Sin `author`; `state.emitter_agent="pull-request-review"` | JSON `author == "pull-request-review"` |
| T3 | Sin author ni emitter | JSON `author == "integration-operator"` |
| T4 | No-regresión: AUT-182 T5 / camino feliz prior clear sigue escribiendo; gates KA-PPR intactos | verde |

Sitio preferido: `qa_attestation.rs` `#[cfg(test)]` (TempDir, 0 literales de store real del piloto).

### L3 — Verificación (Tekton / Argos)

| Paso | Comando | Expectativa |
|------|---------|-------------|
| Unit | `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib` (filtros `qa_attestation` / `resolve_accept_pr_author` / AUT-182) | verde |
| Cierre | `implementation.md` / `execution.md` / `validacion.md` | evidencia real; sin inventar APTO |

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Toda atestación `aprobado` nueva emitida por `try_write_from_ppr` incluye `author` string no vacío (nunca null/ausente). | T1–T3 + review del `json!` |
| **AC-2** | Cascada idéntica a `resolve_accept_pr_author` (inputs → state → emitter_agent → `integration-operator`). | T1–T3 |
| **AC-3** | No-regresión gates PPR/attestation (AUT-134/136/182 / KA-PPR). | T4 + `cargo test -p execute-process --lib` |
| **AC-4** | Sin genoma nuevo; sin exigir `author` en validate accept-pr en esta talla; 0 `docs/todos/` desde Tekton/Argos. | diff |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/qa_attestation.rs` | Incluir `author` en `try_write_from_ppr`; tests T1–T4 |
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | Sin cambio funcional requerido (SSOT ya existe; solo si hace falta reexport/test cruzado) |
| `docs/fixes/aut-267-qa-attestation-author/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores |

## Fuera de alcance

- Fail-closed de `validate_attestation_value` / accept-pr por `author` ausente (compat in-flight).
- Reescribir atestaciones históricas en disco.
- Cambiar default contractual de accept-pr o genoma `accept-pr` v2.0.0.
- Forja de proceso / blueprint genómico nuevo.
- Semillas Kaizen en `docs/todos/` (solo Cumulo / evento).
- Editar `_agent_handoff.md` (runtime).

## Riesgos / no-regresión

- Dependencia `qa_attestation` → `pull_request_review` ya existe; no introducir ciclo nuevo.
- Fixtures de test que parsean el JSON completo pueden ignorar campos extra (serde_json Object) — OK.
- Consumidores que exigían null no deben existir; el contrato correcto es string no vacío.
- No inventar éxito de `cargo test` / paridad KA-TOR en fase Diseño.

## Dependencias

| Ítem | Relación |
|------|----------|
| AUT-134 / AUT-136 | Emisión pre-handoff + promote; superficie donde nace el JSON |
| AUT-182 | Gates prior-phases; tests feliz a conservar |
| AUT-146 | Consumidor accept-pr del gate; se beneficia de documento completo |
| `resolve_accept_pr_author` | SSOT a reutilizar (D1) |

## Remisiones

| Ítem | Destino |
|------|---------|
| Emisión | `qa_attestation.rs` `try_write_from_ppr` (`json!` junto a `SCHEMA`) |
| Resolver | `pull_request_review.rs` `resolve_accept_pr_author` |
| Oráculo unitario | `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib` |

## Artefactos de diseño

Emitidos en esta fase: `spec.md` (este), `plan.md`.
