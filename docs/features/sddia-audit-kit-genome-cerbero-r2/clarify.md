---
feature_name: sddia-audit-kit-genome-cerbero-r2
created: "2026-12-30"
updated: "2026-12-30"
process: feature
purpose: Estabilización Mayeuta — PBI-AUD-3 entidades declarativas de auditoría (3 actions + 2 processes), proyección F5 y RBAC Cerbero Opción R2 sobre tool:sddia-audit-kit
phase: Estabilización de Requisitos
agents: mayeuta
branch_name: feat/sddia-audit-kit-genome-cerbero-r2
persist_ref: docs/features/sddia-audit-kit-genome-cerbero-r2
pbi_ref: AUT-357
tracker_ref: AUT-357
document_id: PBI-AUD-3
execution_id: "fa30c670-6a24-49b4-83a2-414d2d998792"
refinement_execution_id: "529c8ea7-b739-4de5-92a8-b68d1ddd4c60"
norm_ref: features-documentation-pattern
mayeuta_verdict: ok
laudo: audit-genome-declarative-cerbero-r2-generic-gates-p7
open_decisions: 0
effort_est: S
effort_reestimate: M
value_class: BLINDAJE
depends_on:
  - AUT-356
---

# Clarificación — sddia-audit-kit-genome-cerbero-r2

Transcript Mayeuta (2026-12-30). Fase **Estabilización de Requisitos** del proceso `feature`.
Semilla refinada: **PBI-AUD-3** / tracker **AUT-357** (`refine-item` `529c8ea7-b739-4de5-92a8-b68d1ddd4c60`, verdict `refined`, `open_questions: []`).
Dependencia: **AUT-356** / PBI-AUD-2 (`tool:sddia-audit-kit`) — canal tracker AUT-356 cerrado por `accept-pr` (2026-12-30T21:28Z); Argos `APTO` en `docs/features/sddia-audit-kit/validacion.md`.
Provider Linear: sin copia nueva bajo `docs/todos/`. Canal leído: canal tracker AUT-357 (semilla `item.refined.md` del workspace refine-item).
HEAD de referencia declarado en semilla: `aeddafa1b27624ede3bfa5e342165d8e829e3187`. `git_status` vía git-manager: solo `?? docs/features/sddia-audit-kit-genome-cerbero-r2/`.
Esta parada: `clarify.md` + `objectives.md`; diseño Dédalo después.

---

## D0 — Apertura formal

| Pregunta | Decisión |
|----------|----------|
| Proceso | `feature` |
| `feature_name` | `sddia-audit-kit-genome-cerbero-r2` |
| Rama | `feat/sddia-audit-kit-genome-cerbero-r2` |
| `persist_ref` | `docs/features/sddia-audit-kit-genome-cerbero-r2` |
| `document_id` | `PBI-AUD-3` |
| Tracker | **AUT-357** (Linear) |
| `execution_id` | `fa30c670-6a24-49b4-83a2-414d2d998792` |
| Refine previo | `529c8ea7-b739-4de5-92a8-b68d1ddd4c60` — DoR cerrado |
| Dependencia | **AUT-356** (`tool:sddia-audit-kit` ops `snapshot` / `persist`) — `Done` |
| Stop planning | esta parada: estabilización; Dédalo produce `spec.md` / `plan.md` |

**Toll:** un `persist_ref`, un PR, 5 entidades declarativas + extensión genérica de compuertas.

---

## D1 — Estado actual (Filtro A, no narrativa)

| Hecho | Evidencia |
|-------|-----------|
| `tool:sddia-audit-kit` vivo: `context: quality-assurance`, ops cerradas `snapshot` / `persist`, `dynamic_asset/1.0`, `nft_ready: true` | `SddIA/tools/sddia-audit-kit.md` |
| La cápsula exige `meta` (`schemaVersion 2.0`, `entityKind tool`, `entityId sddia-audit-kit`) y `request.op` (serde tag cerrado); sin `meta` → error | `SddIA/tools/sddia-audit-kit/src/lib.rs` (`validate_meta`, `run`) |
| Procesos no hardcodeados caen a `residual_runner::run` → `run_generic` | `execute-process/src/engine/mod.rs` (cola de `run_process`) |
| Fases solo-agente → `agent_runtime::invoke_agent_phase`; resto → `try_invoke_delegates` | `residual_runner.rs` (bloque `delegates_are_only_agents` / `try_invoke_delegates`) |
| `delegate_prefix` solo resuelve `skill:` y `tool:` (no `action:`): una fase con `action:*` queda `simulated` | `phase_capsules.rs` `delegate_prefix` |
| **Hueco 1 — payload:** `try_invoke_delegates` envía `inputs` del proceso tal cual (`build_capsule_payload` = `inputs.clone()`, salvo literal `io-choke`): **no** hay `meta` ni `op` por fase → `tool:sddia-audit-kit` fallaría `MetaInvalid`; Fase 1 y Fase 3 recibirían el mismo payload | `phase_capsules.rs` `build_capsule_payload` / `try_invoke_delegates` |
| **Hueco 2 — Cerbero:** `try_invoke_delegates` → `invoke_tool_capsule_json` (spawn directo) **no** pasa por `apply_pre_invoke_gates`; RBAC de contexto (AUT-354) y gate granular por op solo existen en `sddia-aduana::invoke_capability` | `execute-process/src/engine/capsules.rs` `invoke_tool_capsule_json`; `sddia-aduana/src/engine/invoke_capability.rs` `apply_pre_invoke_gates` |
| Gate granular por op cableado solo para literal `tool:sw-cycle-persist` (`PERSIST_PROVIDER`, `PERSIST_OP_PREFIX`, `ORDINARY_OPS`, `seal` por grant) | `sddia-aduana/src/engine/cerbero_di_rbac.rs`; `invoke_capability.rs` (`req.name == "sw-cycle-persist"`) |
| `sddia-invoke` despacha vía `invoke_capability` con `requester_policies: []` y `process_name: "sddia-invoke"` | `sddia-invoke/src/dispatch.rs` |
| `process-contract` v1.5.0 §3.1 norma `phase_invocations[].invocations[].stdin_json` / `stdin_spec` | `SddIA/process/process-contract.md` |
| **Hueco 3 — paridad contractual:** `phase_invocations` / `stdin_json` / `stdin_spec` **no** se consumen en el motor Rust (0 ocurrencias) | `residual_runner.rs`, `phase_capsules.rs`, `executor.rs`, `capsules.rs`, `mod.rs` |
| **Hueco 4 — read_only:** `agent_runtime.rs` no tiene modo `read_only` / sandbox de escritura (0 ocurrencias) | `execute-process/src/engine/agent_runtime.rs` |
| Fail-closed de cuota ya existe: `PROVIDER_QUOTA_EXCEEDED` → fase `failed` sin failover (AUT-352) | `agent_runtime.rs` (`ERR_PROVIDER_QUOTA_EXCEEDED`, oráculo `aut352_quota_stays_failed`) |
| **Hueco 5 — worktree:** `.SddIA/audits/` **no** figura en `.gitignore` → un `persist` real deja `??` y rompe `worktree_clean: true` | `.gitignore` |
| `actions-contract` v1.3.0: acciones = servicios atómicos de infraestructura; solo invocan Skills/Tools; §2bis prohíbe fases de negocio y glosario `planning…finalize` | `SddIA/actions/actions-contract.md` |
| Nombres `audit-deterministic-snapshot`, `cognitive-readonly-audit`, `audit-report-persist`, `system-deep-audit`, `wave-zero-probe`: **sin colisión** en catálogo ni glosario prohibido | `fs_list SddIA/actions`, `fs_list SddIA/process` |
| `entity-manager` v2.0.0 delega `create` a `*-creator` y sella `Domain_Entity_*` vía `action:emit-domain-mutation` | `SddIA/process/entity-manager.md` |
| F5 = familia `PEGAMENTO_COGNITIVO`: manifiesto `sddia-qa capabilities-manifest --json` derivado dinámicamente | `docs/features/aut-257-capabilities-manifest/objectives.md` |
| `execution-contexts` v1.0.0: `quality-assurance` (auditoría) y `filesystem-ops` (I/O local); `tracker-operations` separado | `SddIA/norms/execution-contexts.md` |

**Corrección a la semilla (Verdad Objetiva):** la afirmación «`execute-process` ya despacha procesos nuevos de forma declarativa» es cierta para el enrutamiento de fases, pero **no** para el payload por fase ni para Cerbero sobre `tool:*` (Huecos 1–3). Sin extensión genérica, Fase 1/Fase 3 no son ejecutables y R2 no se aplicaría en el camino del proceso. La Barrera P7 de la semilla (0 handlers nuevos, 0 `match process_name`, 0 deps) **permite** una extensión genérica; se lauda así (L-GEN).

---

## D2 — Fisuras / tentaciones (triadas)

| ID | Tentación | Clasificación | Resolución |
|----|-----------|---------------|------------|
| L-01 | Añadir handler `system_deep_audit.rs` / rama `match process_name` para cablear fases | *Barrera P7* | **L-P7** / **L-GEN** |
| L-02 | Añadir `if name == "sddia-audit-kit"` en `build_capsule_payload` (calco de `io-choke`) | *Engorde por literal* | **L-GEN** |
| L-03 | Delegar Fase 1/3 a `action:audit-*` esperando que se invoque | *Ceguera empírica* (`delegate_prefix` sin `action:` → `simulated`) | **L-DISPATCH** |
| L-04 | Declarar R2 solo en `cerbero_di_rbac.rs` sin cablearlo en `try_invoke_delegates` | *RBAC decorativo* (Hueco 2) | **L-R2** |
| L-05 | Duplicar constantes `PERSIST_*` para un segundo literal | *Acreción* | **L-R2** (tabla) |
| L-06 | «read_only» como frase de prompt | *Blindaje narrativo* | **L-RO** |
| L-07 | Retry/failover de proveedor ante cuota | *Violación fail-closed* | **L-QUOTA** |
| L-08 | Acción `cognitive-readonly-audit` que invoque LLM/agente | *Viola actions-contract §2/§2bis* | **L-ACT** |
| L-09 | Forjar binarios Rust para las 3 acciones | *Engorde* | **L-ACT** |
| L-10 | Cold test que deja `.SddIA/audits/…` como `??` | *Contradice `worktree_clean`* | **L-WORKTREE** |
| L-11 | Nombrar Cursor/Gemini/OpenAI/Claude/etc. en entidades | *Acoplamiento a proveedor* | **L-AGNOSTIC** |
| L-12 | Delegar a `tracker-operations` / Linear | *Efecto lateral* | **L-TRACKER** |
| L-13 | Escribir `.md` de entidades a mano sin `entity-manager` | *Bypass de gobernanza* | **L-GENOME** |
| L-14 | Hardcodear recuentos (`43`, `21`…) en oráculos | *Oráculo frágil* | **L-QA** |
| L-15 | Encadenar Fase 2→Fase 3 leyendo ficheros arbitrarios del workspace con un binder nuevo | *Acreción de contrato* | **L-HANDOFF** |

---

## D3 — Decisiones estabilizadas

| ID | Decisión |
|----|----------|
| **L-MISSION** | Dar de alta 3 acciones + 2 procesos declarativos de auditoría solo-lectura sobre `tool:sddia-audit-kit`, proyectados en F5, con RBAC Cerbero Opción R2 por operación efectivo en **ambos** caminos de invocación. |
| **L-GENOME** | Alta vía `entity-manager` (`entity_class: action|process`, `lifecycle_operation: create`) → `action-creator` / `process-creator` → `Domain_Entity_*`; UUIDv4, índices (`SddIA/actions/index.md`, `SddIA/process/index.md`) y registro en `SddIA/evolution/`. Prohibido escribir los `.md` por fuera del creator. |
| **L-ACT** | Acciones = servicios atómicos de enrutamiento/política (§2bis), `contract: actions-contract v1.3.0`, `context: quality-assurance`, `capabilities[]` e `inputs`/`outputs` JSON; **sin binario nuevo**. `audit-deterministic-snapshot` → enruta a `tool:sddia-audit-kit` op `snapshot`; `audit-report-persist` → op `persist`; `cognitive-readonly-audit` → contrato de puerta de política (entrada: snapshot saneado; salida: `AuditReportPayload` + `narrative_md`; invariantes read_only / quota fail-closed / agnóstico), **no invoca LLM ni agente** (la cognición vive en la fase `agent:*` del proceso). Cuerpo con secciones conformes a `gate-entity-no-anemia`. |
| **L-PROC** | Procesos `process-contract v1.5.0`: `workspace_template: .SddIA/workspaces/{process_name}/{execution_id}/`, `context: [quality-assurance]`, inputs base `stop_after`/`resume`/`execution_id`, fases con `id` snake_case: `snapshot` (Fase 1) → `cognitive_audit` (Fase 2) → `persist` (Fase 3). `system-deep-audit`: input `profile` enum cerrado `red-team-security | constitutional-drift | pruning-man30 | lab-meta-telemetry`. `wave-zero-probe`: input `axes` = array de exactamente 4 elementos, permutación sin duplicados del mismo enum cerrado. Valor fuera de enum → rechazo pre-ignición (`validate_process_inputs`). |
| **L-DISPATCH** | Fase 1 y Fase 3 declaran `delegates_to: ["tool:sddia-audit-kit"]` (no `action:*`, por `delegate_prefix`); la acción correspondiente se referencia como metadato de trazabilidad, no como delegado ejecutable. Fase 2 declara solo `agent:*` (sin proveedor/modelo). |
| **L-GEN** | Extensión **genérica** y mínima en `execute-process` permitida por la P7 de la semilla: (a) `try_invoke_delegates` honra `phase_invocations[].invocations[].stdin_json` / `stdin_spec.from_process_inputs` de `process-contract` §3.1 (paridad contractual, no semántica nueva) para construir `{meta, request:{op,…}}` por fase; (b) invoca el gate Cerbero por-op tabulado (L-R2) antes del spawn. Prohibido: literales de proceso o de tool en `execute-process`, handlers nuevos, ramas `match process_name`, deps nuevas en `execute-process/Cargo.toml`. Si (a) o (b) exigieran un literal o handler → **blocked** (no se relaja P7). |
| **L-R2** | Opción R2 = gate por operación **tabulado** en `sddia-aduana/src/engine/cerbero_di_rbac.rs`: generalizar `PERSIST_*` a tabla `tool:<slug>` → política por op, preservando byte-a-byte el comportamiento de `sw-cycle-persist` (tests AUT-328 verdes sin cambios de aserción). Filas nuevas: `tool:sddia-audit-kit#snapshot` exige `quality-assurance`; `tool:sddia-audit-kit#persist` exige `quality-assurance` **y** grant explícito `tool:sddia-audit-kit#persist` (mínimo privilegio, análogo a `seal`). Op desconocida/vacía → `CERBERO_RBAC_DENIED` fail-closed + dead-letter. Aplicado en `invoke_capability` (camino `sddia-invoke`, sin proceso → deny salvo `target_executor_rbac`) y en `try_invoke_delegates` (camino proceso). El grant de `persist` lo declaran los 2 procesos en el mecanismo que `verify-process-integrity` acepte (`target_executor_rbac.allowed_ops` por defecto o token en `context`); Dédalo fija cuál. |
| **L-RO** | `read_only` por defecto en Fase 2 = atributo declarativo de fase + **guardia mecánica** post-fase genérica: porcelana Git (vía `skill:git-manager` / evidencia nativa) idéntica antes/después salvo `workspace_path`; desviación → fase `failed` (fail-closed). Opt-out solo explícito en la fase; los 2 procesos nuevos no lo usan. No basta con texto de prompt. |
| **L-QUOTA** | Reutilizar `PROVIDER_QUOTA_EXCEEDED` (AUT-352): fase `failed`, sin failover ni retry, ejecución global `failed` (EV-AUD-005). Oráculo con runtime mock. |
| **L-HANDOFF** | Fase 3 toma `audit_report_payload` + `narrative_md` desde inputs del proceso (`stdin_spec.from_process_inputs`). Fase 2 materializa ese par solo bajo `workspace_path`; el relevo Fase 2→Fase 3 se hace con `resume: true` + mismo `execution_id` hidratando esos inputs. Binder automático fichero→stdin: fuera de alcance (candidato Kaizen vía `agent:cumulo`). |
| **L-WORKTREE** | Añadir `.SddIA/audits/` a `.gitignore` (artefacto de instancia DA-2, análogo a `.SddIA/telemetry/`); así el cold test de Fase 1 + Fase 3 cumple `worktree_clean: true` literal (porcelana vacía salvo el diff de la rama). |
| **L-F5** | Proyección F5 = las 5 entidades aparecen en `sddia-qa capabilities-manifest --json` (derivación dinámica desde `cumulo.paths.json`); si el manifiesto no enumera acciones/procesos, Dédalo amplía su derivación genéricamente (sin recuentos fijos). |
| **L-AGNOSTIC** | 0 menciones a proveedores/modelos comerciales en las 5 entidades (oráculo grep case-insensitive sobre lista cerrada). |
| **L-TRACKER** | 0 delegados/contexto `tracker-operations` en las 5 entidades; 0 escrituras Linear en cold test; canal **AUT-357**; sin `docs/todos/`. |
| **L-QA** | Verde: `sddia-qa gate-entity-no-anemia`, `verify-process-integrity`, `verify-tools-index --json`, `verify-capability-contracts`, `verify-compiled-capsules --json` (invariante `binary_count == crate_count`, `stale_count: 0`, sin número mágico); `RUSTFLAGS="-Dwarnings"` en tests `--lib` de crates tocados. |
| **L-BUILD** | Compilación selectiva `-p` de crates tocados (+ dependientes stale), nunca `--workspace`; `release` + `debug` con `CARGO_TARGET_DIR=SddIA/target`; resellado en ambos perfiles. |
| **L-P7** | 0 ficheros nuevos/modificados en `execute-process/src/engine/handlers/`; 0 nuevos `match process_name`/literales de proceso o tool en `execute-process`; 0 deps nuevas en `execute-process/Cargo.toml`; 0 cambios en `SddIA/tools/sddia-audit-kit/` y `SddIA/crates/sddia-audit-contracts/`. |
| **L-GITLAW** | Git del ciclo solo vía `skill:git-manager`. |
| **L-STOP** | Esta invocación cierra estabilización; handoff a Dédalo. |

---

## D4 — Criterios de aceptación (contrato de Done)

Ver `objectives.md` (AC-1…AC-9). Oráculos mecánicos sugeridos para Dédalo: fase `tool:sddia-audit-kit` sin `stdin_json` → error `MetaInvalid` reproducido (rojo) y verde tras L-GEN; Fase 1 y Fase 3 con `op` distinto por fase; `snapshot` con política `quality-assurance` → allow; `persist` sin grant → `CERBERO_RBAC_DENIED`; op `seal`/desconocida en `sddia-audit-kit` → deny; tests AUT-328 intactos; Fase 2 con mutación simulada fuera de `workspace_path` → `failed`; runtime mock `quota_exceeded` → `failed` sin failover; `profile` fuera de enum y `axes` con 3/5/duplicados → rechazo; grep de proveedores = 0; `git_status` tras cold test = solo diff de rama.

---

## D5 — Preguntas abiertas

Ninguna bloqueante. Cinco huecos empíricos resueltos por laudo, no por suposición: payload por fase (**L-GEN** a), Cerbero en camino proceso (**L-GEN** b / **L-R2**), `phase_invocations` sin implementar (**L-GEN**), `read_only` inexistente (**L-RO**), `.SddIA/audits/` versionable (**L-WORKTREE**). Semántica de `axes[4]` fijada como permutación del enum de perfiles (**L-PROC**). Mecanismo exacto de grant de `persist` y forma de la guardia read_only los fija Dédalo dentro de **L-***.

**Observación de esfuerzo:** la semilla estima `S`; con L-GEN + L-R2 + L-RO el alcance real es `M`. No bloquea; se registra `effort_reestimate: M`.

---

## D6 — Handoff a Dédalo

Entradas: semilla `item.refined.md` (PBI-AUD-3), este `clarify.md`, `objectives.md`, `SddIA/tools/sddia-audit-kit{.md,/src/lib.rs}`, `sddia-aduana/src/engine/{cerbero_di_rbac,invoke_capability}.rs`, `execute-process/src/engine/{phase_capsules,residual_runner,capsules,agent_runtime}.rs`, `sddia-invoke/src/dispatch.rs`, `SddIA/process/{process-contract,entity-manager}.md`, `SddIA/actions/actions-contract.md`, `SddIA/norms/execution-contexts.md`, `.gitignore`.

Restricciones no relajables: P7 de la semilla; extensión solo genérica; R2 tabulado y efectivo en ambos caminos; `sw-cycle-persist` sin regresión; read_only mecánico; quota fail-closed; acciones sin LLM ni binario; agnosticismo; 0 Linear; alta vía `entity-manager`; sin KM desde Mayeuta/Tekton/Argos; sin `docs/todos/`.

Continúa en `spec.md` / `plan.md`.

## Ley aplicada

- `features-documentation-pattern` (un `.md` por fase + frontmatter)
- `CONSTITUTION_CORE` — Triaje C/A/B; Verdad Objetiva
- Proceso `feature`; Git vía `skill:git-manager`
- Barrera P7 «Cero Engorde» (definición de la semilla AUT-357)
- Tracker Linear: sin materializar PBI en `docs/todos/`
