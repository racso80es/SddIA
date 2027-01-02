---
feature_name: sddia-qa-llm-runtime-status
created: "2027-01-02"
updated: "2027-01-02"
process: feature
purpose: Estabilización Mayeuta — AUT-380 primitiva sddia-qa llm-runtime-status --json para diagnóstico de matriz de enrutamiento y disponibilidad
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/sddia-qa-llm-runtime-status
persist_ref: docs/features/sddia-qa-llm-runtime-status
pbi_ref: AUT-380
tracker_ref: AUT-380
execution_id: "c1f86c42-7bec-40fa-b0d1-190e4a593a55"
refinement_execution_id: "f4edfda0-e909-443f-96fd-c8e47dfe0430"
norm_ref: features-documentation-pattern
value_class: INFRA
effort_est: S
priority: 3
mayeuta_verdict: ok
open_decisions: 0
depends_on:
  - AUT-378
baseline_sha: 6ecdd4d5
---

# Clarificación — sddia-qa-llm-runtime-status

Transcript Mayeuta (2027-01-02). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **AUT-380** `[FEATURE] Canal 1 (AI-5): primitiva sddia-qa llm-runtime-status --json para diagnóstico de matriz de enrutamiento y disponibilidad` (`refine-item` `f4edfda0-e909-443f-96fd-c8e47dfe0430`, verdict `refined`, `open_questions: []`).
Provider Linear: sin copia bajo `docs/todos/`. Canal único pedido (`AUT-380`): `.SddIA/state/tracker-outbound/AUT-380.jsonl` (solo operaciones). Cuerpo canónico: `.SddIA/workspaces/refine-item/f4edfda0-e909-443f-96fd-c8e47dfe0430/item.refined.md`.
Anclaje git (MCP `git_status` + `sddia-qa repo-baseline-status --json`): rama `feat/sddia-qa-llm-runtime-status`, `HEAD @ b58558fd`, `porcelain_count: 0`, `worktree_clean: true`. Ancla locked del PBI: `baseline_sha` `6ecdd4d5`.
Esta parada: `clarify.md` + par `objectives` (`objectives.md` + `objectives.json`); diseño Dedalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `sddia-qa-llm-runtime-status` |
| Rama | `feat/sddia-qa-llm-runtime-status` |
| `persist_ref` | `docs/features/sddia-qa-llm-runtime-status` (`PersistKind::Feature`) |
| Tracker | **AUT-380** (Linear), `type: pbi`, `project_slug: core` |
| `execution_id` | `c1f86c42-7bec-40fa-b0d1-190e4a593a55` |
| Refine previo | `f4edfda0-e909-443f-96fd-c8e47dfe0430` — DoR cerrado |
| Dependencias tracker | `depends_on: [AUT-378]` |
| Ancla locked | `baseline_sha` `6ecdd4d5` |
| Época de este expediente | Génesis **V2** (`objectives.md` + `objectives.json` ya presentes tras workspace-init) |
| Stop planning | esta parada: `clarify.md` + `objectives.md` |

**Peaje:** un `persist_ref`, un PR.

---

## D1 — Estado actual (Filtro A, no narrativa)

Las anclas de línea del PBI están locked sobre `6ecdd4d5`. D1 cita el árbol **actual** leído en esta fase. El contraste de líneas no reescribe tokens locked.

| Hecho | Evidencia |
|-------|-----------|
| Resolver AUT-378 presente: `resolve_llm_runtime`, `parse_quota_policy`, `EffortLevel`, `LlmSchemaKind`; v1 si falta `schema_version` o es `1.0.0`; v2 si `2.0.0`; schema distinto fail-closed | `SddIA/engine/sddia-aduana/src/engine/llm_runtime_resolver.rs`; `pub use` en `sddia-aduana/src/lib.rs` |
| Slot `deep_audit` en resolver para `wave-zero-probe` y `system-deep-audit`; `ThinkingProfile` no gana variante `deep_audit` | mismo módulo; tests `aut378_deep_audit_*` |
| `.SddIA/llm-runtime.example.json` declara `schema_version: "2.0.0"` con identificadores genéricos y `by_process` de deep_audit | lectura MCP del example |
| `.SddIA/llm-runtime.local.json` vigente **no** declara `schema_version`; solo `active_provider: cursor` y modelos por proveedor | lectura MCP del local |
| Capa `sanitized_config` (AUT-293): matriz `write_only` / `forbidden` / `readable_mutable`; `PROFILE_KEYS` incluye `llm_runtime_local`; fail-closed DA-2; `SDDIA_AGENT_RUNTIME_COMMAND` es clave `forbidden` | `SddIA/tools/sddia-qa/src/sanitized_config.rs` (ancla locked `L1-60`) |
| Live `sanitized-config --json`: secretos write_only solo `configured`/`source`; `llm_runtime_local` sin `schema_version` | `run_check` en esta fase |
| Subcomando `llm-runtime-status --json` ya cableado en `usage()`, `match cmd`, `lib.rs` y módulo `llm_runtime_status.rs`; `Cargo.toml` de `sddia-qa` declara `sddia-aduana` | lectura MCP de esas fuentes |
| Live `llm-runtime-status --json`: `success: true`, `runtime_schema_version: 1.0.0`, `on_quota_exceeded: fail_closed`, proveedores `cursor`/`antigravity`/`local-llm`/`test`, `0` secretos y `0` rutas absolutas de host en stdout | `run_check` en esta fase |
| Live v1: proyecciones `feature` resuelven `matched_level: v1_active_provider`, `effort: null`; `wave-zero-probe` y `system-deep-audit` quedan en slot `reasoning` (comportamiento v1) | mismo live |
| Manifiesto F5: slug `llm-runtime-status` con `io_contracts: [sddia.qa.llm-runtime-status.output/1.0.0]` y flag `--json` | `capabilities-manifest --json` |
| `verify-contracts-parity --json`: `ok: true`, `checked_schemas: 19` (catálogo `SddIA/contracts`; el schema de salida QA vive en el contrato F5 del manifiesto) | `run_check` |
| Roles `agent:runtime`: `cursor`, `antigravity`, `local-llm`, `test` | `SddIA/core/capability-bindings.md` |
| Rutas Cúmulo: `instance.llm_runtime_local` = `.SddIA/llm-runtime.local.json`; `instance.llm_runtime_example` = `.SddIA/llm-runtime.example.json` | `SddIA/core/cumulo.paths.json` |
| `objectives.md` de workspace-init volcó el YAML del PBI como misión; `objectives.json` tenía un único `OBJ-1` truncado | lectura MCP previa a esta escritura |
| Persist ya contiene `implementation.md`, `execution.md` y `oracle-green.log` de un pase previo; esta fase **no** cierra AC ni reescribe esas fases | `fs_list` del persist_ref |
| Superficies de proceso citadas en memoria acotada: `query-ecosystem-health`, `llm-interaction-audit`, `switch-llm-provider` (conmutación explícita; sin auto-failover) | lectura MCP |

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Reimplementar el resolver de matriz dentro de `sddia-qa` | *PBI depende de AUT-378* | **L-RESOLVER** — proyectar con `resolve_llm_runtime` / `parse_quota_policy` de `sddia-aduana`. |
| L-02 | Invocar inferencia o red para “probar” disponibilidad | *PBI: 0 tokens LLM, disponibilidad no destructiva* | **L-PASSIVE**. |
| L-03 | Volcar `llm-runtime.local.json` crudo, secretos o `command` absoluto | *DA-2 / sanitized_config* | **L-SAN**. |
| L-04 | Mutar runtime local, vault o Git al diagnosticar | *PBI: 100 % solo lectura* | **L-RO**. |
| L-05 | Omitir registro F5 `io_contracts` | *PBI alcance §2* | **L-F5**. |
| L-06 | Tratar ausencia de `schema_version` como error o como `2.0.0` | *AUT-378 L-V1* | **L-V1**. |
| L-07 | Reescribir anclas locked (`L1-60`, `6ecdd4d5`) porque HEAD derivó | *Evidencia locked* | **L-ANCHOR**. |
| L-08 | Materializar semilla en `docs/todos/` | *Provider Linear / KM* | **L-TRACKER**. |
| L-09 | Hardcodear slugs comerciales de modelo en Rust | *PBI* | **L-NOSLUG**. |
| L-10 | Tocar `sddia-core` / `sddia-io` | *Barrera P7* | **L-P7**. |
| L-11 | Inventar un sanitizer paralelo que ignore `sanitized_config` | *PBI: disponibilidad exclusivamente desde esa capa* | **L-SAN**. |
| L-12 | Relajar tests `--lib` con red o procesos externos | *PBI* | **L-TEST**. |
| L-13 | Declarar esta fase como cierre de implementación porque el árbol ya contiene el subcomando | *Jurisdicción Mayeuta = qué/por qué* | **L-STOP** — estabilizar requisitos; Dedalo/Tekton/Argos cierran diseño, forja y verificación. |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Dotar a operadores y agentes de Canal 1 de `sddia-qa llm-runtime-status --json`: primitiva determinista, solo lectura, `0` tokens LLM, que proyecta proveedor/modelo/`effort` efectivos por proceso, agente y perfil cognitivo, y la disponibilidad no destructiva de proveedores configurados, una vez vigente la matriz AUT-378 esquema `2.0.0`, con fallback v1. |
| **L-CMD** | Subcomando canónico: `llm-runtime-status --json` en `SddIA/tools/sddia-qa/`. Invocación APTO: `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa llm-runtime-status --json`. Sin `--json` → error no-cero. |
| **L-RO** | `0` mutaciones en disco, Git, vault o runtime local. `0` tokens LLM. |
| **L-RESOLVER** | La matriz efectiva se proyecta con el resolver puro de AUT-378 (`sddia-aduana`). Precedencia v2: `by_process_agent > by_process > by_agent > by_profile > active_provider`. Incluye `deep_audit` y `effort`. |
| **L-V1** | Ausencia de `schema_version` o `schema_version: 1.0.0` = legado v1 (solo `active_provider`). Schema distinto de `1.0.0`/`2.0.0` = fail-closed. El local vigente de esta instancia es v1. |
| **L-V2** | Con esquema `2.0.0`, la proyección cubre matriz, `effort`, slot `deep_audit` en `wave-zero-probe` y `system-deep-audit`, y política de cuota. |
| **L-PROJ** | El JSON expone combinaciones de proceso, agente y perfil cognitivo suficientes para diagnosticar la resolución efectiva. Dedalo fija el conjunto exacto de filas; Mayeuta exige que `deep_audit` y `effort` sean observables cuando el schema es v2. |
| **L-SAN** | Disponibilidad no destructiva de cada proveedor (`cursor`, `antigravity`, `local-llm`, etc.) se obtiene de la capa `sanitized_config` y de comprobación pasiva de ejecutables/configuración. Sin inferencias. Sin credenciales. Ancla locked: `sanitized_config.rs` `L1-60`. |
| **L-PASSIVE** | Disponibilidad = configuración saneada + presencia pasiva de command/endpoint/bindings. Prohibido ping HTTP, spawn de CLI de inferencia o lectura de valores write_only. |
| **L-DA2** | `0` rutas absolutas de host y `0` secretos en stdout y artefactos. Paths relativos al repo o tokens. |
| **L-F5** | Registrar el JSON Schema de salida en contratos F5 (`io_contracts`) del manifiesto de capacidades y validar paridad en `sddia-qa`. Id observado en árbol: `sddia.qa.llm-runtime-status.output/1.0.0`. |
| **L-NOSLUG** | `0` slugs comerciales de modelo hardcodeados en Rust. El JSON puede reportar el modelo **configurado** en la instancia; no inventa ni fija slugs de producto. |
| **L-P7** | `0` cambios en `SddIA/sddia-core/`, `0 B` en `SddIA/sddia-io/`, techo `109,000` LOC. Base locked del PBI: `106,240 / 109,000`. |
| **L-TEST** | Tests `--lib` deterministas, `< 1 ms`, sin red ni procesos externos: resolución v2, fallback v1, matriz saneada sin secretos ni rutas absolutas (DA-2) y validación de esquema. |
| **L-DEP** | Dependencia directa: **AUT-378**. El resolver debe estar disponible en el árbol de esta rama. |
| **L-ANCHOR** | Evidencia locked se conserva: `SddIA/sddia-core`, `SddIA/sddia-io`, `SddIA/target/release/sddia-qa`, `SddIA/tools/sddia-qa`, `SddIA/tools/sddia-qa/src/sanitized_config.rs`, `L1-60`, `6ecdd4d5`, `AUT-378`, `antigravity`, `cursor`, `deep_audit`, `effort`, `io_contracts`, `llm-runtime-status`, `local-llm`, `sanitized_config`, `sddia-qa`. |
| **L-GIT** | Git solo vía `skill:git-manager`. Esta fase Mayeuta no muta git. No invocar la cápsula `git-manager` como tool del agente. |
| **L-TRACKER** | Canal AUT-380; sin fichero nuevo en `docs/todos/`. KM solo `agent:cumulo` / `Kaizen_Alert_Required`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dedalo. |

---

## D4 — Criterios de aceptación (contrato de Done)

| ID | Criterio |
|----|----------|
| **AC-1** | `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa llm-runtime-status --json` devuelve JSON válido conforme a su schema F5 registrado en `io_contracts`. |
| **AC-2** | Proyecta la matriz efectiva resuelta (v2 y fallback v1) y la disponibilidad no destructiva de proveedores con `0` tokens LLM, `0` secretos y `0` rutas absolutas de host. |
| **AC-3** | Tests `--lib` en verde (`< 1 ms`) y barrera P7 intacta (techo `109,000`). |

---

## D5 — Preguntas abiertas

Ninguna bloqueante (`open_decisions: 0`). El refine `f4edfda0-…` cerró DoR con `verdict: refined` y `open_questions: []`.

Dedalo fija: forma exacta del JSON de salida; conjunto de filas de proyección (procesos/agentes/perfiles); cómo `llm-runtime-status` consume `sanitized_config` sin filtrar claves `forbidden`/`write_only`; registro F5; re-anclaje de líneas al HEAD; delta LOC P7. El árbol actual ya contiene cableado del subcomando: Dedalo contrasta ese estado con L-SAN / L-PROJ / L-F5 sin reabrir el qué.

Limitación de evidencia: `runtime-concurrency-status --json` reportó `safe_to_mutate: false` por `mutating_active` con token `feature` (esta ejecución). Mayeuta no muta git. `git_status` MCP devolvió porcelain vacío; el SHA lo aportó `repo-baseline-status --json` (`b58558fd`). No se ejecutó `--lib` en esta fase.

---

## D6 — Handoff a Dedalo

Entradas: `item.refined.md` (AUT-380, refine `f4edfda0-…`), este `clarify.md`, `objectives.md`, `objectives.json`, `llm_runtime_resolver.rs`, `sanitized_config.rs`, `llm_runtime_status.rs`, `capabilities_manifest.rs`, `main.rs`/`lib.rs`/`Cargo.toml` de `sddia-qa`, `.SddIA/llm-runtime.example.json`, `.SddIA/llm-runtime.local.json`, `capability-bindings.md`, `cumulo.paths.json`, custodia AUT-378 y AUT-293.

Restricciones no relajables: solo lectura; 0 tokens LLM; resolver AUT-378; v1 sin `schema_version`; disponibilidad desde `sanitized_config` + comprobación pasiva; DA-2; 0 secretos; F5 `io_contracts`; P7; 0 slugs comerciales hardcodeados; tests `--lib` sin red; dependencia AUT-378.

Continúa en `spec.md` / `plan.md`.

## Evidencia locked (sin erosión)

`SddIA/sddia-core` · `SddIA/sddia-io` · `SddIA/target/release/sddia-qa` · `SddIA/tools/sddia-qa` · `SddIA/tools/sddia-qa/src/sanitized_config.rs` · `L1-60` · `6ecdd4d5` · `AUT-378` · `SddIA/sddia-core/` · `SddIA/sddia-io/` · `SddIA/tools/sddia-qa/` · `SddIA/tools/sddia-qa/src/sanitized_config.rs:L1-60` · `antigravity` · `baseline_sha` · `cursor` · `deep_audit` · `effort` · `io_contracts` · `llm-runtime-status` · `local-llm` · `sanitized_config` · `sddia-qa`

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter; `objectives` es slot pareado v2)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Tracker Linear: sin materializar PBI en `docs/todos/`
- Aduana MCP `sddia-workspace-server` exclusiva para artefactos del piloto
