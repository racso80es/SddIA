---
feature_name: aut-373-persistence-v2-e2e-activation
created: "2027-01-01"
updated: "2027-01-01"
process: feature
purpose: "Estabilización Mayeuta de AUT-373 (PBI-4e): suite E2E de convivencia V1ReadOnly / V2Strict, activación v2 por defecto y validación Cerbero R2 seal"
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/aut-373-persistence-v2-e2e-activation
persist_ref: docs/features/aut-373-persistence-v2-e2e-activation
pbi_ref: AUT-373
tracker_ref: AUT-373
refinement_execution_id: "8e83cb6e-b981-4e8c-9213-2382e097cc80"
norm_ref: features-documentation-pattern
value_class: FIABILIDAD
effort_est: S
priority: medium
mayeuta_verdict: ok
laudo: aut-373-e2e-v1-v2-default-v2-writers-cerbero-seal
open_decisions: 0
audit_source: .SddIA/audits/1970-01/9c8b5eb8-0dc5-46ba-b897-35ac4bd4bf6e/audit-report.json
audit_findings:
  - WZ-E1-02
  - WZ-E2-04
  - WZ-E3-01
depends_on:
  - AUT-372
enables:
  - PBI-5
execution_id: "bb169870-1af0-4d82-ad3a-5bfc23e6ac2d"
---
# Clarificación — aut-373-persistence-v2-e2e-activation

Fase **Estabilización de Requisitos** del proceso `feature`. Parada posterior: diseño Dedalo (`spec.md`, `plan.md`).

Semilla canónica: requisitos refinados de **AUT-373** (PBI-4e) en `item.refined.md` del EXEC `refine-item` `8e83cb6e-b981-4e8c-9213-2382e097cc80` (verdict `refined`, `open_questions: []`). Provider Linear: el canal único pedido (`AUT-373`) se resolvió leyendo `.SddIA/state/tracker-outbound/AUT-373.jsonl` (solo operaciones) y el refinamiento citado. Hallazgos de origen: `WZ-E1-02`, `WZ-E2-04` y `WZ-E3-01` del acta `9c8b5eb8`.

Anclaje git (MCP `git_status` + `sddia-qa repo-baseline-status --json`): rama `feat/aut-373-persistence-v2-e2e-activation`, `HEAD @ a54f8722`, `head_eq_main_eq_origin: true`, porcelain único `?? docs/features/aut-373-persistence-v2-e2e-activation/`.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `aut-373-persistence-v2-e2e-activation` |
| Rama | `feat/aut-373-persistence-v2-e2e-activation` |
| `persist_ref` | `docs/features/aut-373-persistence-v2-e2e-activation` (`PersistKind::Feature`) |
| Tracker | **AUT-373** (Linear), `project_slug: core` |
| `execution_id` | `bb169870-1af0-4d82-ad3a-5bfc23e6ac2d` |
| Refine previo | `8e83cb6e-b981-4e8c-9213-2382e097cc80` — DoR cerrado |
| Dependencia | **AUT-372** (PBI-4d): `validacion.md` `global: APTO`; canal tracker `accept-pr` 2027-01-01T14:32:06Z |
| Relación | Cierra Bloque 2. Habilita **PBI-5** (retirada de scraping textual) |
| Época de este expediente | Génesis **V1** (`objectives.md` sin `objectives.json`). Permanece `V1ReadOnly` (**L-V1RO**) |

**Peaje:** un `persist_ref`, un PR.

---

## D1 — Estado actual verificado (lectura directa de fuentes en `HEAD @ a54f8722`)

Las anclas de línea del PBI están locked sobre `baseline_sha: 02fe1e0f`. Tras AUT-370/371/372 el árbol avanzó; D1 cita el estado **actual**. El fichero vivo `SddIA/process/wave-zero-probe.md` ya no contiene el bloque `L36-L41` del acta (el orquestador fija `as_of` dinámico); `WZ-TEL-01` permanece observación de laboratorio fuera de Bloque 2.

| Hecho | Evidencia |
|-------|-----------|
| `resolve_genesis_schema_from`: input `cycle_schema` (`v2`/`v1`) gana; si ausente, `SDDIA_CYCLE_PERSIST_V2` truthy → V2; si no, **V1** | `sw-cycle-persist/src/ops/epoch_io.rs` `resolve_genesis_schema_from`; test `optin_precedence_input_over_env` |
| `workspace_init` invoca `resolve_genesis_schema_from(inputs.cycle_schema, env_truthy("SDDIA_CYCLE_PERSIST_V2"))` | dump de `workspace_init.rs` vía runtime; AUT-370 `DD-OPTIN` |
| Este `persist_ref` nació V1: solo `objectives.md` stub, sin `objectives.json` | `fs_list` del persist_ref; `phase_reports.json` `objectives_path` |
| `detect_epoch`: `V2Strict` si existe algún `{slot}.json`; `V1ReadOnly` si solo `.md`; `.json` + `.md` huérfano de otro slot → `MixedSchemaVersion` | `sw-cycle-persist/src/epoch.rs` |
| Slots pareados: `objectives`, `plan`, `execution`, `validacion`. `clarify` / `spec` / `implementation` permanecen solo `.md` | `slots.rs` `PAIRED_SLOTS`; `features-documentation-pattern` v1.3.0 |
| Productores AUT-370 ya emiten pares `objectives` y `validacion` en `V2Strict`. Gates AUT-371 y sello AUT-372 ya son epoch-aware | `validacion.md` APTO de AUT-370/371/372 |
| Runtime de diseño proyecta `spec.md` y `plan.md` como `.md`. `agent_runtime.rs` no menciona `plan.json` ni `execution.json`. Contratos Dedalo/Tekton siguen pidiendo `plan.md` / `execution.md` | `agent_runtime.rs` `DESIGN_PROJECTION_FILES`; `process/feature.md`; `agents/dedalo.md`; `agents/tekton.md` |
| Expedientes AUT-370/371/372 y este AUT-373 son V1 (sin `.json` de slot) | `fs_list` de esos persist_ref |
| Fixture histórico `docs/features/fixture-lab-done-gate-lab/` solo `.md` | `fs_list` |
| Alias `docs/refactor/man-59-capsule-json-io-v2-defaults/` solo `.md`; `PersistRef::parse_existing` acepta `docs/refactor/<slug>` sin renombrar | `persist_ref.rs`; `fs_list` |
| Pathspec v2 de digest ya enumera `docs/refactor/**/validacion.json` y `docs/refactors/**/validacion.json` | AUT-372 `spec.md` §3 |
| Cerbero R2: `filesystem-ops` autoriza ops ordinarias; `seal` exige `tool:sw-cycle-persist#seal` o `allowed_ops`; sin grant → `CERBERO_RBAC_DENIED` / `seal-grant-missing` | `sddia-aduana/.../cerbero_di_rbac.rs`; `sddia-qa run-cargo-test -p sddia-aduana --lib cerbero_di_rbac` → **26 passed** |
| Workspace-server: `PersistServerProfile::default().allow_seal == false`; `seal` denegado salvo perfil explícito | `sddia-workspace-server/src/cerbero.rs` |
| Contratos de proceso `feature`, `bug-fix`, `refactorization` declaran `filesystem-ops` y **no** declaran `tool:sw-cycle-persist#seal`. `delivery-close-cycle` declara solo `ecosystem-evolution`. Tool `sw-cycle-persist.md` declara `context: filesystem-ops` | frontmatter de esos `.md` |
| Barrera P7 viva: `aut354_ac3_p7_line_budget` verde; `sw-cycle-persist` ya es dependencia de `execute-process` | `run_check`; `execute-process/Cargo.toml` |
| `verify-contracts-parity --json` → `ok: true`, 19 schemas. `verify-compiled-capsules --json` → `success: true`, `binary_count: 43`, `crate_count: 43`, `stale_count: 0`, `missing_count: 0` | `run_check` en esta fase |
| AUT-370 D5 / AUT-371 D5 / AUT-372 L-SCOPE dejaron el opt-in en default V1 y los escritores de `plan`/`execution` fuera de aquellos PBI, aplazados a PBI-4e | clarify de AUT-370, AUT-371, AUT-372 |

---

## D2 — Fisuras detectadas

| ID | Fisura | Efecto si se ignora | Resolución |
|----|--------|---------------------|------------|
| **F-01** | Génesis productiva sigue en V1 salvo opt-in | AC-2 imposible: expedientes nuevos no emiten v2 por defecto | **L-DEFAULT** |
| **F-02** | Dedalo/Tekton y la proyección MCP escriben `plan.md` / `execution.md` sin `.json` | En cuanto un agente escribe el `.md` huérfano, `detect_epoch` → `MixedSchemaVersion` y el ciclo v2 aborta | **L-WRITERS** |
| **F-03** | Convertir este expediente (o AUT-370/371/372) a v2 | Viola L-V1RO y mezcla épocas en históricos | **L-V1RO** |
| **F-04** | Activar v2 default y retirar del todo `cycle_schema: v1` | Laboratorio y fixtures V1 de génesis pierden el canal explícito; Dedalo cierra si el escape V1 permanece | **L-DEFAULT** |
| **F-05** | Tratar `filesystem-ops` como grant de `seal` | Rompe R2; DCC/PPR sellarían sin política explícita | **L-GRANT** |
| **F-06** | Declarar el grant `seal` en `feature`/`bug-fix` para agentes IDE | Mayeuta/Dedalo/Tekton/Argos no sellan; el sello vive en DCC/`accept-pr`/ELF | **L-GRANT** |
| **F-07** | Incluir `WZ-TEL-01` / reescribir `wave-zero-probe.md` | Fuera de Bloque 2 | **L-TEL** |
| **F-08** | Suite E2E solo `--lib` de productores, sin ciclo `plan`/`execution`/`validacion`/`diff_seal` | AC-1 no queda cubierto | **L-E2E** |
| **F-09** | Alias `docs/refactor/` leído como raíz distinta o renombrado | Rompe históricos MAN-59 | **L-ALIAS** |
| **F-10** | Tocar `sddia-core` / `sddia-io` / Cargo.toml | Viola Barrera P7 | **L-P7** |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Consolidar la convivencia `V1ReadOnly` / `V2Strict`, emitir v2 por defecto en expedientes **nuevos**, cubrir el ciclo completo v2 de `feature` y `bug-fix`, preservar fixtures V1 y el alias `docs/refactor/`, certificar Barrera P7 + `KA-TOR-01`, y verificar el grant Cerbero R2 `tool:sw-cycle-persist#seal`. |
| **L-DEFAULT** | En censo `New`, la génesis productiva emite v2 **sin** exigir `SDDIA_CYCLE_PERSIST_V2` ni `cycle_schema: v2`. Se retira la guarda de transición de AUT-370 (default V1). `cycle_schema: v1` puede permanecer como escape explícito de laboratorio; Dedalo fija si el env invertido (`SDDIA_CYCLE_PERSIST_V2=0`) u otro canal V1 sigue vivo. CI y runtime de producto, sin input, nacen v2. |
| **L-AUTH** | En expedientes existentes la autoridad sigue siendo el censo / `detect_epoch`: `V2Strict` opera v2; `V1ReadOnly` opera v1. El default nuevo **no** convierte históricos. |
| **L-V1RO** | Un expediente v1 existente (incluido **este** `persist_ref`, fixtures `fixture-lab-*`, alias `docs/refactor/man-59-…` y los persist AUT-370/371/372) permanece v1, sin conversión ni mutación destructiva. Esta fase escribe solo `clarify.md` y `objectives.md`. |
| **L-WRITERS** | AC-1 y AC-2 exigen ciclo completo v2. En `V2Strict`, los escritores de `plan` (Dedalo / proyección MCP) y `execution` (Tekton) emiten el **par** `{slot}.json` + `{slot}.md` vía `FsDualArtifactStore` / `write_pair`. Un `.md` pareado sin `.json` en directorio v2 es `MixedSchemaVersion` fail-closed. En `V1ReadOnly` se conserva la escritura solo-`.md`. `spec.md`, `clarify.md` e `implementation.md` siguen solo `.md`. Dedalo cierra el cómo (runtime, agentes, proyección). Cerrar criterios `objectives.json` (`open` → cerrado) forma parte del ciclo v2 verificable. |
| **L-E2E** | La suite E2E cubre: (1) ciclo `feature` v2 `objectives` → `spec`/`plan`/`execution` → `validacion` → `diff_seal` → `delivery_close` → `accept_pr`; (2) el mismo arco en `bug-fix`; (3) fixtures `V1ReadOnly` sin regresión; (4) alias `docs/refactor/` bajo regla binaria. Oráculo preferente: tests de integración bajo `execute-process/tests/` (fuera de P7) más vacunas `--lib`. Dedalo fija si hay smoke de proceso además de fixtures. |
| **L-ALIAS** | `PersistRef::parse_existing("docs/refactor/<slug>")` sigue aceptando el alias, conserva `relative_path` histórico y no renombra. La regla binaria v1/v2 aplica igual que en `docs/refactors/`. Escritura canónica nueva permanece plural `docs/refactors/`. |
| **L-SEAL-E2E** | En el ciclo v2 de la suite, `validacion` se sella (`validated_*_sha`, `diff_digest`, `sealed.payload_sha256 == integrity.state_sha256`) y los gates binarios AUT-371 / sello AUT-372 quedan verdes de extremo a extremo. |
| **L-GRANT** | AC-3 verifica el grant R2 con pruebas deterministas ya existentes y las que Dedalo añada si falta cobertura de contrato: `filesystem-ops` solo **no** sella; `tool:sw-cycle-persist#seal` (o `allowed_ops`) sí; workspace-server deniega `seal` por defecto; `verify-contracts-parity --json` verde. No se concede `seal` implícito a agentes de `feature`/`bug-fix`. Si DCC o el ELF invocan `seal` bajo Cerbero DI, el contrato del **invocante del sello** declara el grant; Dedalo confirma la superficie exacta sin ampliar `execution-contexts.md` salvo necesidad demostrada. |
| **L-P7** | Barrera P7: `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/` (incl. `imprenta.rs`), `0` handlers y `0` dependencias nuevas en `execute-process/Cargo.toml`. Techo `109_000` LOC. Helpers en `sw-cycle-persist`; tests largos en `execute-process/tests/`. |
| **L-CAPSULE** | `KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`. Sin conteo mágico. Blast radius: recompilar y sellar al menos `sw-cycle-persist-capsule`, `execute-process`, `sddia-qa`, `sddia-artifacts` en `release`+`debug`. |
| **L-TEL** | `WZ-TEL-01` (`wave-zero-probe.md` `L36-L41` locked sobre `02fe1e0f`) queda fuera de Bloque 2. |
| **L-PBI5** | PBI-5 (retirada de scraping) queda habilitado solo tras este PBI; no se ejecuta aquí. `RATCHET_LAUDO` en `clarify.md` permanece fuera. |
| **L-TEST** | Vacunas `--lib` vía `sddia-qa run-cargo-test` en verde para `sw-cycle-persist`, `sw-cycle-persist-capsule`, `execute-process` y `sddia-qa`. `--lib` de `execute-process` **siempre filtrado**. Suite E2E/integración cubre AC-1..AC-4. Prohibido pipe sin `set -o pipefail`. |
| **L-GIT** | Git de producto vía `skill:git-manager`. Esta fase Mayeuta no muta git. No invocar la cápsula `git-manager` como tool del agente. |
| **L-TRACKER** | Canal AUT-373; sin fichero nuevo en `docs/todos/`. KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo. |

---

## D4 — Criterios de aceptación y oráculos de cierre

| ID | Criterio |
|----|----------|
| **AC-1** | La suite E2E verifica ciclos completos `feature` y `bug-fix` en `V2Strict`, convivencia con fixtures `V1ReadOnly` y alias `docs/refactor/`, todos en verde. |
| **AC-2** | Expedientes nuevos emiten artefactos v2 por defecto, con pares de slots pareados, sellado criptográfico y gates binarios en verde de extremo a extremo. |
| **AC-3** | El grant Cerbero R2 `tool:sw-cycle-persist#seal` queda verificado por pruebas deterministas y contratos en paridad (`sddia-qa verify-contracts-parity --json` en verde). |
| **AC-4** | `git diff` confirma Barrera P7 (`0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, `0` handlers/deps nuevas en `execute-process`) y `sddia-qa verify-compiled-capsules --json` cumple `KA-TOR-01` (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). |

**Oráculos de cierre verificables:**

1. Vacunas `--lib` vía `sddia-qa run-cargo-test` en verde para `sw-cycle-persist`, `sw-cycle-persist-capsule`, `execute-process` y `sddia-qa` ( `--lib` de `execute-process` filtrado).
2. Suite E2E/integración de convivencia v1/v2 (AC-1, AC-2) en verde.
3. Pruebas Cerbero R2 de `seal` (deny sin grant / allow con `tool:sw-cycle-persist#seal`) y `sddia-qa verify-contracts-parity --json` en verde.
4. `aut354_ac3_p7_line_budget` (`<= 109_000`) y `verify-compiled-capsules --json` con invariante `KA-TOR-01`.

---

## D5 — Preguntas abiertas, riesgos y limitaciones de evidencia

Sin preguntas bloqueantes (`open_decisions: 0`). Dedalo cierra en diseño: canal residual V1 de laboratorio; mecanismo exacto de escritores `plan`/`execution` y cierre de `criteria`; si la suite es solo fixtures de integración o incluye smoke de proceso; superficie contractual del grant `seal` en DCC/ELF; delta LOC P7.

| Riesgo | Mitigación / Nota |
|--------|-------------------|
| Activar default v2 antes de escritores duales | **L-WRITERS** es precondición de AC-1/AC-2; no se activa génesis v2 productiva dejando `plan.md`/`execution.md` huérfanos. |
| Este ciclo AUT-373 es V1 | **L-V1RO**: la suite E2E usa fixtures/tempdirs v2; no se convierte este persist_ref. |
| Esfuerzo PBI `S` vs escritores + E2E | El PBI declara `effort_est: S`. Si el delta real de escritores supera S, Dedalo lo declara en `spec.md`/`plan.md` sin recortar AC. |
| `feature`/`bug-fix` sin token `seal` | Correcto para agentes; el sello no es fase de Mayeuta/Tekton/Argos. **L-GRANT**. |
| `wave-zero-probe.md` vivo ≠ ancla locked | D1 cita el árbol actual; `WZ-TEL-01` no entra en alcance. |
| Presupuesto P7 | AUT-372 cerró con oráculo P7 verde; Dedalo mide `HEAD` y presupuesta delta. |

**Limitaciones de evidencia en fase Mayeuta:** no se ejecutó la suite E2E (aún no existe) ni `--lib` completo de los cuatro paquetes (cierre de Tekton/Argos). Sí se ejecutaron en vivo: `repo-baseline-status`, `verify-contracts-parity`, `verify-compiled-capsules`, `aut354_ac3_p7_line_budget` y `sddia-aduana --lib cerbero_di_rbac` (26 passed). `sddia-workspace-server` no expone target `--lib`; la denegación MCP de `seal` se contrastó por lectura de `cerbero.rs`. El total LOC P7 no lo imprime el oráculo.

---

## D6 — Handoff a Dedalo

**Entradas:** este `clarify.md`, `objectives.md`, `item.refined.md` (AUT-373, refine `8e83cb6e-…`), acta `9c8b5eb8` (`WZ-E1-02`, `WZ-E2-04`, `WZ-E3-01`), `ops/epoch_io.rs` (`resolve_genesis_schema_from`), `epoch.rs`, `slots.rs`, `persist_ref.rs`, `agent_runtime.rs` (proyección `plan.md`), `process/{feature,bug-fix,refactorization,delivery-close-cycle}.md`, `cerbero_di_rbac.rs`, `sddia-workspace-server/src/cerbero.rs`, custodia AUT-370/371/372, fixtures `fixture-lab-done-gate-lab` y `docs/refactor/man-59-capsule-json-io-v2-defaults`.

**Puntos que Dedalo debe cerrar en `spec.md` y `plan.md`:**

1. Nuevo default de `resolve_genesis_schema_from` y destino residual de `cycle_schema` / env.
2. Escritores duales de `plan` y `execution` en `V2Strict` (runtime, proyección MCP, agentes) y cierre de `criteria`.
3. Forma de la suite E2E (integración vs smoke) para `feature`, `bug-fix`, fixtures V1 y alias `docs/refactor/`.
4. Superficie contractual del grant `tool:sw-cycle-persist#seal` sin concederlo a agentes de ciclo.
5. Delta LOC P7, blast radius de cápsulas, comandos filtrados de `sddia-qa run-cargo-test` y plan de fixtures.

---

## Fuera de alcance

- Retirada de scraping textual (`PBI-5`).
- `WZ-TEL-01` / reescritura de `wave-zero-probe.md`.
- Conversión de expedientes históricos v1 (incluido este persist_ref).
- Cambios de esquema DTO v2.
- Cambios en `SddIA/sddia-core/`, `SddIA/sddia-io/`, nuevos handlers o dependencias en `Cargo.toml`.
- Semillas Kaizen bajo `docs/todos/`.
- Conceder `seal` implícito por `filesystem-ops`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter canónico; este expediente V1 no emite `objectives.json`).
- Git exclusivamente vía `skill:git-manager`.
- KM solo `agent:cumulo` o evento `Kaizen_Alert_Required`.
- Aduana MCP `sddia-workspace-server` exclusiva para artefactos del piloto.
