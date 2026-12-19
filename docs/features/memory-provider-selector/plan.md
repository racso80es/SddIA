---
feature_name: memory-provider-selector
created: "2026-12-19"
updated: "2026-12-19"
process: feature
branch_name: feat/memory-provider-selector
persist_ref: docs/features/memory-provider-selector
pbi_ref: AUT-300
document_id: PBI-MEM-02
execution_id: "17eedbda-914f-4e89-9975-098d7a3d4ae9"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: ide-implementation
status: phases-closed-pre-resume
phases:
  - id: T0-memory-provider-resolve
    status: done
    intent: Módulo resolve_memory_tool_id con precedencia MAN-36 + fallback bindings
  - id: T1-cutover-call-sites
    status: done
    intent: Retirar hardcodes en evolution / user_preference / aiua_stimulus
  - id: T2-precedence-tests
    status: done
    intent: Tests AC-2 + oráculo AC-1 fuera de cfg(test)
  - id: T3-env-example
    status: done
    intent: Documentar claves en .dev/.env.example
  - id: T4-verify-ac-capsules
    status: done
    intent: Build -p, seal, KA-TOR, DCC suite — L-BUILD / AC-4
rbac_ok: true
scope: "Selector memory.provider / SDDIA_MEMORY_PROVIDER — cutover hardcode execute-process"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-300.jsonl"
depends_on:
  - AUT-298
---

# Plan / Blueprint — memory-provider-selector

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-300** / **PBI-MEM-02**).

`target_executor_rbac.allowed_policies` esperadas: `filesystem-ops`, `source-control`, `quality-assurance` (y `system-operations` si el host lo exige para shell).

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`cargo test/build -p execute-process`, seal, DCC) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → entity-manager | **no usar** — 0 DA-2 (**L-CRATE** / clarify L-06) |

**Prohibido:** TODOs bajo `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`); diff `sddia-io`; `pub use cognitive_memory::*`.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Memory provider resolve"
    intent: "Crear memory_provider_resolve.rs con MAN-36 + load_binding_rows; sin default hardcodeado."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 Cutover call-sites"
    intent: "Sustituir literales en evolution/user_preference/aiua_stimulus; errores genéricos."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 Precedence + AC-1 oracle"
    intent: "Tests SO≻instancia≻global/binding; assert cero literales fuera de cfg(test)."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 Env example"
    intent: "Documentar SDDIA_MEMORY_PROVIDER / memory.provider en .dev/.env.example."
    delegates_to: ["skill:filesystem-manager"]
  - name: "T4 Verificación AC + cápsulas"
    intent: "L-BUILD: release -p, seal stale, verify-compiled-capsules, DCC; docs forja."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager"]
```

---

## T0 — Módulo `memory_provider_resolve`

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | `engine/memory_provider_resolve.rs` | `resolve_memory_tool_id`, `normalize_memory_provider`, constantes `ENV_*` / `VAULT_*` / `CAP_*` |
| T0.2 | Precedencia | SO `SDDIA_MEMORY_PROVIDER` → instancia `memory.provider` → global → `load_binding_rows` |
| T0.3 | Normalización | Aceptar `tool:name` o `name`; devolver `name` para invoke |
| T0.4 | Fail-closed | Binding ausente → error; **cero** default Rust `lancedb-memory-adapter` (**AC-3**) |
| T0.5 | `engine/mod.rs` | `mod memory_provider_resolve;` + `pub use` selectivo si hace falta |

**Guardas:** no tocar `sddia-io`; no mutar contrato `CognitiveMemoryPort`; no añadir clave a `VAULT_PRECEDENCE_KEYS`.

**Commit** (`git-manager`): `feat(execute-process): add MAN-36 memory provider resolver`.

---

## T1 — Cutover call-sites (**AC-1**)

| # | Archivo | Acción |
|---|---------|--------|
| T1.1 | `memory_evolution_ingest_core.rs` | Eliminar `LANCEDB_ADAPTER_TOOL`; resolver `CAP_EVOLUTION_STORE`; mensajes sin literal fijo |
| T1.2 | `handlers/user_preference.rs` | Idem con `CAP_PREF_VECTOR`; helper genérico |
| T1.3 | `handlers/aiua_stimulus.rs` | `invoke_thought_graph` usa `CAP_THOUGHT_GRAPH`; **no** tocar literales dentro de `#[cfg(test)]` salvo necesidad |

**Commit:** `feat(execute-process): resolve memory tool via provider selector`.

---

## T2 — Tests de precedencia y oráculo de superficie

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | Test SO ≻ instancia ≻ global | Fixture tempdir con `.dev/.env` + `.SddIA/.dev/.env` + bindings mínimos; setenv `SDDIA_MEMORY_PROVIDER` |
| T2.2 | Test binding fallback | Sin vault ni SO → fila `tool:lancedb-memory-adapter` normalizada |
| T2.3 | Oráculo AC-1 | Test o script de forja que falle si el literal aparece fuera de `#[cfg(test)]` en los 3 archivos |
| T2.4 | `cargo test -p execute-process --lib` | Verde en tests del resolver + regresiones handlers |

**Commit:** `test(execute-process): memory provider precedence and surface oracle`.

---

## T3 — Plantilla de bóveda

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | `.dev/.env.example` | Bloque comentado `SDDIA_MEMORY_PROVIDER` / `memory.provider` + nota MAN-36 |

**Commit:** `docs(env): document SDDIA_MEMORY_PROVIDER precedence`.

---

## T4 — Verificación AC + cápsulas (**L-BUILD** / **AC-4**)

### Secuencia obligatoria (execute-process cambia)

1. Congelar código de T0–T3.
2. `cargo clippy --manifest-path SddIA/Cargo.toml -p execute-process --all-targets -- -D warnings` (si el host lo exige).
3. `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process` — **prohibido** `cargo build --workspace` / bandera de workspace.
4. Detectar stale: si `sddia-qa` o `sw-cycle-persist-capsule` (u otras afectadas) quedan stale →
   `execute-process --seal-capsules --inputs '<JSON>'` con `"names"`, `"write_genome": false`, `"write_witness": true`.
5. El reseal (**paso 4**) ocurre **antes** de:
   - `cargo test --manifest-path SddIA/Cargo.toml -p execute-process --lib`
   - `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh`
6. `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
7. Confirmar **0 DA-2** (sin entity-manager / mutación genoma).
8. Confirmar `sddia-io` sin diff; `ports/mod.rs` sin glob de `cognitive_memory`.
9. Docs forja: `implementation.md` + `execution.md`.

**Commit(s):** cierre verificación; Git solo `skill:git-manager`.

---

## Orden de ejecución Tekton

1. T0 (resolver) → T1 (cutover).
2. T2 (tests/oráculo) → T3 (env example).
3. T4 (L-BUILD + AC-4 + docs).

No adelantar MEM-03…05. No materializar PBI en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-4 según `spec.md` / `objectives.md`.
- Laudos L-MISSION, L-KEYS, L-PREC, L-SSOT, L-SURFACE, L-PORT, L-MOD, L-IO, L-CAPSULE, L-BUILD, L-TRACKER, L-GIT respetados.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-300** / documento **PBI-MEM-02**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Default hardcodeado "por si falta binding" | Fail-closed; default solo en SSOT (**AC-3**) |
| Bóveda pisa SO vía `VAULT_PRECEDENCE_KEYS` | No registrar `SDDIA_MEMORY_PROVIDER` ahí (**L-PREC**) |
| Dejar un call-site con literal | Oráculo T2.3 + checklist T1 |
| Scope creep a ops del puerto / schemas | Abortar; fuera en spec §9 |
| Diff accidental `sddia-io` | Diff gate en T4; revert |
| Seal después del suite → stale falso | Secuencia L-BUILD estricta en T4 |
| Mensajes de error con literal del tool | Usar texto genérico o tool id **resuelto** dinámicamente |
