---
feature_name: sw-cycle-persist-rbac-granular
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/sw-cycle-persist-rbac-granular
persist_ref: docs/features/sw-cycle-persist-rbac-granular
pbi_ref: AUT-328
tracker_ref: AUT-328
execution_id: "5634b3b3-c628-4dc4-a61f-c78f49130752"
refinement_execution_id: "50a4e524-97e9-4814-9fd4-4dcacc373832"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: diseno-blueprint
status: blueprint-ready
phases:
  - id: T0-ola0-red-oracles
    status: done
    intent: Baseline hermético y captura oracle-red.log antes de genoma productivo
  - id: T1-cerbero-di-rbac-granular
    status: done
    intent: Autorización DI por operación; seal exige grant explícito
  - id: T2-mcp-entrada-controlada
    status: done
    intent: Superficie MCP sw_cycle_persist; seal deny por defecto
  - id: T3-genome-workspace-server
    status: done
    intent: entity-manager update sddia-workspace-server + evolution
  - id: T4-verify-ac-capsules
    status: done
    intent: AC-1…7, seal cápsulas, DCC, docs forja
rbac_ok: true
scope: "Opción R2 RBAC granular sw-cycle-persist; ELF único; sin reabrir AUT-324/AUT-327 ni ampliar execution-contexts"
---

# Plan / Blueprint — sw-cycle-persist-rbac-granular (`AUT-328`)

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0. Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`.

`target_executor_rbac.allowed_policies` de Tekton: `ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations` (más `chaos-engineering`, `tracker-operations`).

## Viabilidad RBAC

| Cápsula | Context | ¿Permitida? |
|---------|---------|-------------|
| `skill:filesystem-manager` | `filesystem-ops` | sí |
| `skill:shell-executor` | `system-operations` | sí (`cargo test/clippy/build`, `sddia-qa`, búsquedas) |
| `skill:git-manager` | `source-control` | sí — única vía Git (**L-GIT**) |
| `action:execute-process` | `ecosystem-evolution` | sí — `entity-manager` (tool workspace-server) y `--seal-capsules` |
| `action:crypto-broker` | `quality-assurance` (broker; no se declara en `delegates_to` de este plan) | no invocar directo; la forja `entity-manager` lo usa internamente |
| `tool:sw-cycle-persist` | `filesystem-ops` | sí — smoke de cápsula ordinaria; **prohibido** `seal` en esta forja |
| `tool:sddia-qa` | binario vía `shell-executor` | sí |
| `tool:sddia-workspace-server` | `filesystem-ops` | sí — rebuild del binario residente |

**Prohibido:** bifurcar el ELF; abrir `--tool` vía `run_check`; ampliar `execution-contexts.md`; reabrir DTOs/ops v2 o contexto/ELF de AUT-324; tratar `filesystem-ops` como grant de `seal`; clasificar `reseal_validacion` como ordinaria; escribir pares `.json` en este expediente; editar tools a mano; TODOs bajo `docs/todos/`; `--workspace` en `release`; aceptar `idempotent` como mutación de `entity-manager`; invocar `seal` de persistencia en la forja.

Patrones: el catálogo `directories.patterns` no aporta UUID aplicable; el plan no etiqueta `[PATTERN-…]`.

---

## Fases declarativas

```yaml
phases:
  - id: t0_ola0_red_oracles
    name: "T0 Ola 0 baseline y oráculos en rojo"
    intent: "Registrar baseline y capturar fallo AC-1..AC-7 en oracle-red.log antes de materializar RBAC productivo."
    delegates_to: ["skill:git-manager", "skill:shell-executor", "skill:filesystem-manager"]
  - id: t1_cerbero_di
    name: "T1 Cerbero DI granular"
    intent: "collect_persist_op_grants, authorize_persist_operation, invoke-time gate, tests AUT-328."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t2_mcp_entry
    name: "T2 Entrada MCP controlada"
    intent: "Tool sw_cycle_persist, perfil default deny seal, reuso resolve_native_capsule/invoke_skill, --tool intacto."
    delegates_to: ["skill:filesystem-manager", "skill:shell-executor"]
  - id: t3_genome
    name: "T3 Genoma workspace-server"
    intent: "entity-manager update sddia-workspace-server + hash + evolution."
    delegates_to: ["action:execute-process", "skill:shell-executor", "skill:filesystem-manager"]
  - id: t4_verify_close
    name: "T4 Verificar AC y cápsulas"
    intent: "AC-1..AC-7, seal, KA-TOR, DCC, implementation.md/execution.md."
    delegates_to: ["skill:shell-executor", "skill:filesystem-manager", "skill:git-manager", "action:execute-process"]
```

---

## T0 — Ola 0 (**KZ-PRM-01** / AC-1…AC-7)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline | `git-manager status`; anotar untracked (`docs/features/sw-cycle-persist-rbac-granular/`, `docs/audits/AUT-328.md`); no exigir porcelain vacío mientras el diseño no esté commiteado. Registrar en `execution.md` el estado real, ausencia de `.events`/`orchestration`/`telemetry`/`_lab` en raíz si aplica, y baseline `cargo test -p execute-process -p sddia-workspace-server` **antes** de stubs |
| T0.2 | Stubs rojos | Tests/oráculos que fallen: `authorize_persist_operation` ausente; `seal` con solo `filesystem-ops` aún no denegado por API nueva; `tools/list` sin `sw_cycle_persist` |
| T0.3 | Captura | Persistir salida en `docs/features/sw-cycle-persist-rbac-granular/oracle-red.log` **antes** de T1 |

**Commit** (`git-manager`): `test(cerbero): capture persist rbac red oracles`.

---

## T1 — Cerbero DI granular (**AC-1** / **AC-2** / **AC-3** / **D-TOKEN** / **D-POLICY** / **D-SEAL** / **D-INVOKE** / **D-CRYPTO**)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `collect_persist_op_grants` | Lista, mapa y tokens en `allowed_policies`; normaliza `#op` |
| T1.2 | `authorize_persist_operation` | Cuadro `spec.md` §4.2; deny `RbacDenied` |
| T1.3 | Bind-time | `validate_di_rbac` conserva firma; `tool:sw-cycle-persist` exige `filesystem-ops`; bind no concede `seal` |
| T1.4 | Invoke-time | `invoke_tool_for_process` extrae `op` y deniega antes del spawn; dead-letter en deny |
| T1.5 | Crypto / resto | `action:crypto-broker` y allow por `context` intactos; `ac_r5_*` verdes |
| T1.6 | Tests | `ac_aut328_allow_ordinary_*`, deny/allow `seal` (token y `allowed_ops`), `filesystem-ops` solo no sella, `reseal_validacion` deny, op desconocida deny |
| T1.7 | Verde parcial | `cargo test -p execute-process --lib cerbero_di_rbac::` |

**Commit:** `feat(cerbero): authorize sw-cycle-persist by operation`.

---

## T2 — Entrada MCP (**AC-4** / **AC-5** / **D-MCP-NAME** / **D-SERVER-PROFILE** / **D-SERVER-SEAL** / **D-KEEP** / **D-WIRE**)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | `project.rs` | Leer `mcp.sw_cycle_persist.allow_seal`; default `false` |
| T2.2 | `cerbero.rs` | `PersistServerProfile` + `persist_op_allowed`; `--tool` L115-117 intacto |
| T2.3 | `server.rs` | `tools/list` publica `sw_cycle_persist`; `tools/call` gate de op + `invoke_skill(..., "sw-cycle-persist")` |
| T2.4 | Deny | `seal` default; `reseal_validacion`; `use_fake_fs`; tool arbitraria; `--tool` |
| T2.5 | Allow ordinario | `read`/`write`/`patch_state`/`validate` + v1 read con perfil default |
| T2.6 | Allow seal | Solo con `allow_seal: true` en perfil de test |
| T2.7 | Conservar | `fs_*` / `git_status` / `run_check` despacho actual |
| T2.8 | Verde | `cargo test -p sddia-workspace-server` |

**Commit:** `feat(workspace-server): add governed sw_cycle_persist MCP entry`.

---

## T3 — Genoma workspace-server (**D-GENOME** / KZ-PRM-04)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | `entity-manager` | `entity_class: tool`, `entity_name: sddia-workspace-server`, `lifecycle_operation: update`, `version: "1.0.0"`, superficie `sw_cycle_persist` |
| T3.2 | Hash | `handoff_hash_signature_new != old` |
| T3.3 | Índice | Fila `sddia-workspace-server` alineada |
| T3.4 | Persist tool | `sw-cycle-persist.md` intacto (ops, hash, uuid) |
| T3.5 | Anemia / EDA | `gate-entity-no-anemia` + cobertura uuid `e8f9a0b1-…` |
| T3.6 | Evolución | Registro correlacionado del diff material |
| T3.7 | Expediente | Esta feature **sigue** en `.md` v1 |

**Commit:** `docs(tools): update workspace-server genome for persist MCP`.

---

## T4 — Verificación AC + cápsulas (**AC-6** / **AC-7** / **L-CAPSULE**)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | Congelar + tests | clippy + `cargo test -p execute-process -p sddia-workspace-server` **antes** de `release` |
| T4.2 | Release selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --release --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-workspace-server`; recompilar `sw-cycle-persist` solo si stale. **PROHIBIDO `--workspace`**. |
| T4.3 | Seal | `execute-process --seal-capsules` JSON inline (`write_genome: false`, `write_witness: true`; nunca ruta de fichero) |
| T4.4 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (**sin** número mágico) |
| T4.5 | ELF | `resolve_native_capsule` usa `sw-cycle-persist`; residual `sw-cycle-persist-capsule` no es SSOT |
| T4.6 | DCC | `bash SddIA/scripts/qa/run-dcc-pre-pr-validation-suite.sh` → evidencia bajo `persist_ref` |
| T4.7 | Docs | `implementation.md`, `execution.md` (sin literales prohibidos de clarify), `validacion.md` mapa plano `AC-n: APTO` |

**Commit(s):** cierre verificación / docs vía `skill:git-manager`.

---

## Orden de ejecución Tekton

```text
T0 → T1 → T2 → T3 → T4
```

- T2 puede empezar tras T1 (perfiles independientes; constantes de ops compartidas por literales).
- T3 después de T2 para alinear genoma con la superficie ya implementada.
- T4 solo con T1–T3 verdes.

### Secuencia de build obligatoria (T4)

1. Debug: clippy `-D warnings` + `cargo test` de `execute-process` y `sddia-workspace-server`.
2. Detectar stale: `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`.
3. Release solo `-p` afectados — **PROHIBIDO `--workspace`**.
4. Resellar JSON inline.
5. KA-TOR-01 — igualdad binarios/crates; stale/missing 0; success true.
6. DCC + docs. `validacion.md`: `AC-1: APTO` … `AC-7: APTO`.

Residentes tocados (`execute-process`, `sddia-workspace-server`): aplicar **KZ-PRM-05** (build + restart `sddia-*` si el host lo exige) antes de `delivery-close-cycle`.

No reabrir AUT-324/AUT-327. No materializar KM en `docs/todos/`. No emitir pares `.json` en este `persist_ref`.

## Criterios de salida del blueprint

- AC-1…AC-7 según `spec.md` / `objectives.md`, cada uno con oráculo de `spec.md` §8.
- Laudos L-* y decisiones D-* respetados.
- ELF único; `seal` privilegiado; `--tool` denegado.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-328**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| `filesystem-ops` concede `seal` en bind | Bind no autoriza `seal`; invoke + tests AC-2 (**D-BIND** / **D-SEAL**) |
| Meter `#seal` en `allowed_policies` y romper intersección de otros proveedores | Tokens `#` se recolectan como grants y no se usan como contexto S+ (**D-POLICY**) |
| Abrir `--tool` para llegar al ELF | Superficie MCP nombrada; L115-117 intacto (**D-KEEP** / **L-DENY**) |
| `cerbero_allow_tool` sigue falso y bloquea la entrada nueva | Gate dedicado de `sw_cycle_persist` antes del deny genérico (**D-MCP-GATE**) |
| Perfil servidor fail-open de `seal` | Default `allow_seal: false`; test deny (**D-SERVER-SEAL**) |
| Forja manual de la tool | Solo `entity-manager` (**D-GENOME**) |
| Cápsulas stale / residual | Rebuild `-p` + invariante igualdad; ELF canónico `sw-cycle-persist` (**L-CAPSULE** / **L-ELF**) |
| Autorizar `.json` en este expediente | Patrón v1 hasta merge (**L-DOCS-NOW**) |
| Reabrir DTOs o partir el binario | Abort scope (**L-DEP** / **L-ELF**) |
