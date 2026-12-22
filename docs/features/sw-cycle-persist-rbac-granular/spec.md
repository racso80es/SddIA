---
feature_name: sw-cycle-persist-rbac-granular
created: "2026-12-22"
updated: "2026-12-22"
process: feature
base: main
scope: "Opción R2: RBAC granular por operación de sw-cycle-persist en Cerbero DI y entrada MCP controlada en sddia-workspace-server sobre ELF único"
branch_name: feat/sw-cycle-persist-rbac-granular
persist_ref: docs/features/sw-cycle-persist-rbac-granular
pbi_ref: AUT-328
tracker_ref: AUT-328
execution_id: "5634b3b3-c628-4dc4-a61f-c78f49130752"
refinement_execution_id: "50a4e524-97e9-4814-9fd4-4dcacc373832"
norm_ref: features-documentation-pattern
architecture_ref: SDDIA-ARTIFACTS-ARCH-PRINCIPLES v1.3.0 (§6.4 Opción R2)
epic: FORJA-PERSISTENCIA-V2-BLOQUE1
agent: dedalo
phase: diseno-blueprint
version_spec: "1.0.0"
status: blueprint-ready
mayeuta_verdict: ok
laudo: sw-cycle-persist-rbac-granular-r2
depends_on:
  - AUT-324
  - AUT-327
impacts_doc: true
---

# Especificación técnica — sw-cycle-persist-rbac-granular (`AUT-328`)

Entrada: `objectives.md` + `clarify.md` (laudos L-*) + semilla refinada **AUT-328** (refine `50a4e524-…`, verdict `refined`, `open_questions: []`). Dependencias cerradas: **AUT-324** APTO (`docs/fixes/aut-324`) y **AUT-327** APTO (`docs/features/sw-cycle-persist-v2`). Esta spec cierra las decisiones que Mayeuta dejó a Dedalo (**L-DESIGN**): forma de política `tool:sw-cycle-persist#<op>` frente a `allowed_ops`, nombre de la superficie MCP, expresión de autorización explícita de `seal` en el perfil del servidor, e inclusión de ops v1 de lectura. Conserva el laudo.

### Impacto en Documentación

- `SddIA/tools/sddia-workspace-server.md` + fila `SddIA/tools/index.md` — vía `entity-manager` (`lifecycle_operation: update`); superficie MCP `sw_cycle_persist` y perfil de ops.
- `SddIA/engine/execute-process/src/engine/cerbero_di_rbac.rs` — código de aduana DI; sin mutar genoma de proceso.
- Este expediente permanece en patrón v1 (solo `.md`) hasta el merge; pares `.json` de fase quedan fuera de este `persist_ref`.

## 0. Evidencia anclaje (revalidada Dedalo)

| Artefacto | Estado vivo | Implicación forja |
|-----------|-------------|-------------------|
| `resolve_requester_policies` | Lee `target_executor_rbac.allowed_policies` o `context[]` del proceso. Ausente `allowed_ops` | Extender recolección de grants de operación; conservar lectura de contextos S+ |
| `provider_allowed_for_requester` | Autoriza el proveedor completo por intersección de `context`; regla especial `action:crypto-broker` exige `cryptography-broker` | Conservar ambas reglas. `tool:sw-cycle-persist` sigue exigiendo `filesystem-ops` para el allow de proveedor |
| `validate_di_rbac` | Recorre bindings; deny → `CerberoDiCode::RbacDenied` (`CERBERO_RBAC_DENIED`); dead-letter `Cerbero_Di_Rbac_Failed` | El bind-time no concede `seal`. El chequeo por operación vive en invoke + API nueva testeable |
| Tests DI vivos | `ac_r5_gate_pass_cerbero_deny`, `ac_r5_allow_when_context_matches`, `resolve_policies_from_inputs` | Permanecen verdes. Añadir casos AUT-328 de ops ordinarias y `seal` |
| Tool `sw-cycle-persist` | `context: filesystem-ops`; hash `sha256:3712e44d…`; uuid `c4a8f2e1…`; ops v1+v2 | Consumir genoma. ELF canónico único `sw-cycle-persist`. Residual `sw-cycle-persist-capsule` en `target/` permanece no-SSOT |
| Cápsula | Envelope `meta` 2.0; `CapsuleOp` tipado; dispatch sin consulta Cerbero | La aduana vive en Cerbero DI y en workspace-server, no en el ELF |
| Proceso `feature` / `bug-fix` | `context` incluye `filesystem-ops` | Conceder ese contexto autoriza ops ordinarias; `seal` sigue denegado |
| `SERVER_CONTEXTS` / `tool_context` / `cerbero_allow_tool` | Solo `fs_*`, `git_*`, `run_check` | Conservar. Añadir superficie MCP nombrada sin abrir `--tool` |
| `validate_entity_manager_argv` | L115-117: `--tool` / `--tool=` → `CERBERO_DENY: --tool not authorized via run_check` | Invariante de cierre AC-4 |
| `resolve_native_capsule` / `invoke_skill` | Resuelve ELF `SddIA/target/{release,debug}/<name>` e invoca stdin JSON | Reutilizar para `sw-cycle-persist` |
| `method_tools_list` / `method_tools_call` | Publica `fs_*`, `git_status`, `run_check`. Nombre desconocido → `CERBERO_DENY: tool not permitted` | Publicar `sw_cycle_persist`; herramientas arbitrarias siguen denegadas |
| `.SddIA/project.md` | `mcp.allowed_executables` y `docs`; ausente perfil de persist | Autorización explícita de `seal` vía `mcp.sw_cycle_persist.allow_seal` |
| Dependencias | AUT-324 y AUT-327 `validacion.md` global **APTO** | Consumir cerradas (**L-DEP**) |
| Git | `?? docs/features/sw-cycle-persist-rbac-granular/` + `?? docs/audits/AUT-328.md` | Ola 0 registra el árbol real; Dedalo no toca el audit |
| Patrones | `directories.patterns` indexa `ssot-paths-resolution` | Ningún `[PATTERN-<uuid>]`; no inventar UUID |
| Cápsulas | ELF `SddIA/target/release/sw-cycle-persist` presente; residual `sw-cycle-persist-capsule` coexistente | Invariante `binary_count == crate_count`; sin número mágico |

## 1. Contexto y decisiones cerradas por Dedalo

Cerrar el hueco R2: Cerbero autoriza `sw-cycle-persist` por operación y `sddia-workspace-server` ofrece entrada gobernada al ELF único.

| ID | Decisión Dedalo |
|----|-----------------|
| **D-TOKEN** | Token canónico de operación: `tool:sw-cycle-persist#<op>` con `<op>` en snake_case del conjunto cerrado de la cápsula. |
| **D-POLICY** | Forma canónica de declaración: `target_executor_rbac.allowed_ops`. Acepta lista de tokens `tool:sw-cycle-persist#<op>` **o** mapa `{ "sw-cycle-persist": ["seal", …] }`. Equivalente laudado: el mismo token presente en `allowed_policies` se recolecta como grant de operación y **no** se interpreta como contexto S+. `allowed_policies` permanece el conjunto de contextos de `execution-contexts.md`. |
| **D-COLLECT** | Nueva función `collect_persist_op_grants(process_inputs, requester_policies) -> HashSet<String>` normaliza tokens y nombres de op a un conjunto de ops concedidas de forma explícita. `resolve_requester_policies` conserva su contrato actual (contextos S+ / `context[]` del proceso). |
| **D-ORDINARY** | Conjunto ordinario R2: `read`, `write`, `patch_state`, `validate`. Allow cuando el solicitante tiene `filesystem-ops` (permiso ordinario del proveedor). Grants explícitos de esas ops son aditivos. |
| **D-V1READ** | Ops v1 de solo lectura / resolución (`resolve_persist_ref`, `read_validacion`, `check_open_acs`, `verify_diff_seal`) se autorizan con el mismo permiso ordinario que **D-ORDINARY**. Entran en la superficie MCP. |
| **D-SEAL** | `seal` exige **simultáneamente** permiso ordinario (`filesystem-ops`) **y** grant explícito `tool:sw-cycle-persist#seal` (o `allowed_ops` que contenga `seal`). `filesystem-ops` por sí solo deniega `seal`. |
| **D-RESEAL** | `reseal_validacion` queda fuera del conjunto ordinario. En DI y en MCP se deniega fail-closed (`CERBERO_RBAC_DENIED` / `CERBERO_DENY`). La cápsula conserva `reseal_forbidden_in_v2` para época v2. |
| **D-UNKNOWN** | Op ausente, vacía o fuera del conjunto cerrado → denegación fail-closed, sin invocar el ELF. |
| **D-BIND** | `validate_di_rbac` conserva el allow de proveedor `tool:sw-cycle-persist` por intersección `filesystem-ops`. Ese allow cubre el conjunto ordinario + lecturas v1. El bind **no** concede `seal`. Si la fase declara `requested_op` / `persist_op`, el bind aplica también `authorize_persist_operation`. |
| **D-INVOKE** | Toda invocación de la cápsula `sw-cycle-persist` extrae `request.op` (o `op` en raíz) y llama `authorize_persist_operation`. Deny → `CerberoDiCode::RbacDenied` + dead-letter `Cerbero_Di_Rbac_Failed`. El camino de librería `cycle_persist` (crate, no ELF) permanece fuera de este corte. |
| **D-API** | API pública testeable en `cerbero_di_rbac.rs`: `authorize_persist_operation(requester_policies, op_grants, op) -> Result<(), CerberoDiError>`. Firma actual de `validate_di_rbac` se conserva para no romper `ac_r5_*` ni `ac_r9_rbac_deny_never_reaches_envelope_regression`. |
| **D-CRYPTO** | `action:crypto-broker` sigue exigiendo `cryptography-broker`. El resto de proveedores sigue el allow por intersección de `context`. |
| **D-MCP-NAME** | Superficie MCP: tool name `sw_cycle_persist` (snake_case, alineado a `fs_*` / `git_status` / `run_check`). |
| **D-MCP-ARGS** | `arguments` es el envelope `capsule-json-io` 2.0 (`meta` + `request`). El servidor reenvía ese JSON por stdin a `invoke_skill(..., "sw-cycle-persist", ...)`. `meta` ausente o inválido lo rechaza la cápsula; el servidor rechaza `request.op` ausente antes de invocar. |
| **D-MCP-GATE** | `cerbero_allow_tool` permanece `false` para nombres fuera de `fs_*` / `git_*` / `run_check`. `method_tools_call` trata `sw_cycle_persist` como superficie gobernada **antes** del deny genérico: extrae `op`, aplica el perfil del servidor, y solo entonces invoca el ELF. |
| **D-SERVER-PROFILE** | Perfil por defecto del servidor: allow de **D-ORDINARY** + **D-V1READ**; `seal` deny; `reseal_validacion` deny; `use_fake_fs: true` deny. |
| **D-SERVER-SEAL** | Autorización explícita de `seal` en el servidor: `mcp.sw_cycle_persist.allow_seal: true` en `.SddIA/project.md`. Ausente o `false` → deny. Tests unitarios construyen el perfil en memoria. |
| **D-KEEP** | `SERVER_CONTEXTS`, `tool_context` y `cerbero_allow_tool` para `fs_*` / `git_*` / `run_check` permanecen. `validate_entity_manager_argv` sigue denegando `--tool` (L115-117). `run_check` no gana `sw-cycle-persist` en la allowlist gobernada. |
| **D-ELF** | Un único ELF canónico `sw-cycle-persist`. Package cápsula permanece `sw-cycle-persist-capsule`. Cero bifurcación de binario de sellado. |
| **D-WIRE** | Workspace-server reutiliza `resolve_native_capsule` e `invoke_skill`. Cero dependencia de crate hacia `execute-process`. Las constantes de conjuntos de ops se replican en `cerbero.rs` del servidor con los mismos literales. |
| **D-GENOME** | Mutación de `sddia-workspace-server.md` + índice vía `entity-manager` (`lifecycle_operation: update`). `sw-cycle-persist.md` no cambia de ops; hash/uuid de esa tool permanecen. `version: "1.0.0"` de ambas tools se conserva en este corte. |
| **D-PROCESS** | Este corte no muta `process/feature.md` ni añade `tool:sw-cycle-persist` a `delegates_to` de fases. El proceso `feature` sigue declarando `filesystem-ops`; eso autoriza ops ordinarias y deniega `seal`. |

Laudos Mayeuta que permanecen no relajables: **L-MISSION**, **L-GRANULAR**, **L-ORDINARY**, **L-SEAL**, **L-V1OPS**, **L-RESEAL**, **L-CRYPTO**, **L-CLOSED**, **L-ENTRY**, **L-KEEP**, **L-ELF**, **L-DEP**, **L-CAPSULE**, **L-SCOPE**, **L-TRACKER**, **L-GIT**, **L-DESIGN**.

## 2. Arquitectura objetivo

```mermaid
flowchart TB
  REQ["Solicitante DI\nallowed_policies + allowed_ops"] --> COL["collect_persist_op_grants"]
  COL --> BIND["validate_di_rbac\nproveedor + filesystem-ops"]
  BIND --> INV["authorize_persist_operation\nrequest.op"]
  INV -->|ordinario / v1 read| ELF["ELF único sw-cycle-persist"]
  INV -->|seal sin grant| DENYDI["CERBERO_RBAC_DENIED\n+ dead-letter"]
  MCP["MCP tools/call\nsw_cycle_persist"] --> GATE["perfil servidor\nD-SERVER-PROFILE"]
  GATE -->|ordinario / v1 read| CAP["resolve_native_capsule\n+ invoke_skill"]
  GATE -->|seal default| DENYM["CERBERO_DENY"]
  CAP --> ELF
  KEEP["fs_* / git_* / run_check\n--tool L115-117"] --> ADUANA["aduana MCP intacta"]
```

Reglas de capas:

1. **Cerbero DI** autoriza proveedor por contexto y operación de `sw-cycle-persist` por grant.
2. **Workspace-server** autoriza la superficie MCP y el perfil de ops; reutiliza cápsulas nativas.
3. **Cápsula** permanece el ELF único; dispatch interno intacto.
4. **Matriz** `execution-contexts.md` permanece sin contexto nuevo.
5. **Documentación de esta feature:** solo `.md`.

## 3. Layout de módulos

```text
SddIA/engine/execute-process/src/engine/
  cerbero_di_rbac.rs          # collect_persist_op_grants + authorize_persist_operation + tests AUT-328
  capsules.rs                 # invoke_tool_for_process: gate op cuando tool = sw-cycle-persist
  capability_di_reactor.rs    # bind-time: requested_op opcional; dead-letter intacto
SddIA/tools/sddia-workspace-server/src/
  cerbero.rs                  # perfil persist + deny seal/reseal/--tool
  server.rs                   # tools/list + tools/call sw_cycle_persist
  capsules.rs                 # resolve_native_capsule / invoke_skill ya existentes
  project.rs                  # mcp.sw_cycle_persist.allow_seal
SddIA/tools/sddia-workspace-server.md
SddIA/tools/index.md
```

`SddIA/tools/sw-cycle-persist/**` y el crate librería `sw-cycle-persist` se consumen; este corte no reabre DTOs, época ni store.

## 4. Política DI (**AC-1** / **AC-2** / **AC-3** / **D-TOKEN** / **D-POLICY** / **D-SEAL**)

### 4.1 Recolección de grants

```rust
pub fn collect_persist_op_grants(
    process_inputs: &Value,
    requester_policies: &[String],
) -> HashSet<String>;
```

Fuentes, en unión:

1. `process_inputs.target_executor_rbac.allowed_ops` como array de strings.
2. `process_inputs.target_executor_rbac.allowed_ops` como objeto; clave `sw-cycle-persist` → array de ops.
3. Cualquier entrada de `requester_policies` o de `allowed_policies` con prefijo `tool:sw-cycle-persist#`.

Normalización: `tool:sw-cycle-persist#seal` y `seal` colapsan a `seal`. Token de otra tool se ignora. String vacío se ignora.

### 4.2 Autorización por operación

```rust
pub fn authorize_persist_operation(
    requester_policies: &[String],
    op_grants: &HashSet<String>,
    op: &str,
) -> Result<(), CerberoDiError>;
```

| Op | Condición de allow |
|----|--------------------|
| `read` `write` `patch_state` `validate` | `filesystem-ops` ∈ `requester_policies` |
| `resolve_persist_ref` `read_validacion` `check_open_acs` `verify_diff_seal` | igual que ordinario (**D-V1READ**) |
| `seal` | `filesystem-ops` ∈ políticas **y** `seal` ∈ `op_grants` |
| `reseal_validacion` | deny siempre en este corte (**D-RESEAL**) |
| otra / vacía | deny (**D-UNKNOWN**) |

Deny produce:

```text
code: CerberoDiCode::RbacDenied
as_str: CERBERO_RBAC_DENIED
```

Mensaje incluye proveedor `tool:sw-cycle-persist`, op pedida y causa (`ordinary-missing` \| `seal-grant-missing` \| `reseal-forbidden` \| `unknown-op`).

### 4.3 Bind-time

`validate_di_rbac`:

1. Conserva skip lab, bindings vacíos, políticas vacías → `ConfigError`, revocación, path de proveedor.
2. Conserva `action:crypto-broker` y allow por intersección.
3. Si `provider == "tool:sw-cycle-persist"` y el contexto `filesystem-ops` no intersecta → `RbacDenied`.
4. Si intersecta, el bind permite el proveedor para uso ordinario. `seal` no queda autorizado por este paso.

El reactor y el executor, cuando invoquen la cápsula, aplican **D-INVOKE**. `write_cerbero_di_dead_letter` se reutiliza en deny de operación.

### 4.4 Invoke-time

En `invoke_tool_for_process`, si `tool_name == "sw-cycle-persist"`:

1. Extraer `op` de `payload.request.op` o `payload.op`.
2. Resolver políticas del proceso (`process_name` conocido → `context[]` del proceso; `process_inputs` si el caller los propaga).
3. `collect_persist_op_grants` + `authorize_persist_operation`.
4. Deny → error que contiene `CERBERO_RBAC_DENIED`; cero spawn del ELF.
5. Allow → invocación actual de cápsula.

Si `process_name` es `None` y no hay políticas resolubles → fail-closed (`RbacDenied`).

## 5. Superficie MCP (**AC-4** / **AC-5** / **D-MCP-NAME** / **D-SERVER-PROFILE** / **D-SERVER-SEAL**)

### 5.1 `tools/list`

Añadir:

```json
{
  "name": "sw_cycle_persist",
  "description": "Governed invoke of ELF sw-cycle-persist",
  "inputSchema": {
    "type": "object",
    "properties": {
      "meta": { "type": "object" },
      "request": { "type": "object" }
    },
    "required": ["meta", "request"]
  }
}
```

Las nueve tools actuales permanecen.

### 5.2 `tools/call`

Orden de aduana para `name == "sw_cycle_persist"`:

1. Extraer `arguments.request.op`.
2. Si `use_fake_fs == true` → `CERBERO_DENY: use_fake_fs not permitted`.
3. Clasificar op con el mismo cuadro de §4.2, sustituyendo grants DI por el perfil del servidor:
   - ordinario + v1 read → allow
   - `seal` → allow solo si `allow_seal == true`
   - `reseal_validacion` / desconocida / ausente → `CERBERO_DENY`
4. `invoke_skill(sddia_repo, "sw-cycle-persist", arguments, child_env)`.
5. Telemetría `finish_tool` igual que el resto de tools.

Cualquier otro `name` no reconocido sigue el camino actual: `cerbero_allow_tool` falso → `CERBERO_DENY: tool not permitted`.

### 5.3 Perfil del servidor

```rust
pub struct PersistServerProfile {
    pub allow_seal: bool,
}

pub fn persist_op_allowed(profile: &PersistServerProfile, op: &str) -> bool;
```

Carga: `load_project_config` lee `mcp.sw_cycle_persist.allow_seal` (bool). Default `false`.

### 5.4 Invariantes conservados

- `validate_entity_manager_argv` L115-117 intacto; test de regresión `--tool`.
- `run_check` no invoca `sw-cycle-persist`.
- `fs_*` y `git_status` despachan igual.

## 6. ELF único y cápsulas (**AC-5** / **AC-7** / **L-ELF** / **L-CAPSULE**)

- `resolve_native_capsule(sddia_repo, "sw-cycle-persist")` busca `SddIA/target/{release,debug}/sw-cycle-persist`.
- El residual `sw-cycle-persist-capsule` en `target/` no se invoca y no es SSOT.
- Post-forja: `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.

## 7. Genoma workspace-server (**D-GENOME**)

Vía única: `action:execute-process` `process_name: entity-manager`:

| Input | Valor |
|-------|--------|
| `entity_class` | `tool` |
| `entity_name` | `sddia-workspace-server` |
| `lifecycle_operation` | `update` |
| semilla | cuerpo que declara superficie MCP `sw_cycle_persist`, perfil default deny `seal`, contextos RBAC vigentes |

Exigir `handoff_hash_signature_new != handoff_hash_signature_old`. Rechazar `idempotent` como mutación aplicada (**KZ-PRM-04**). Actualizar fila de índice. Edición manual del `.md` de la tool queda fuera de vía.

`sw-cycle-persist.md` permanece: 10 ops, `filesystem-ops`, hash `sha256:3712e44d…`, uuid `c4a8f2e1-9b3d-4e7a-8c1f-2d5e6a7b8c9d`.

## 8. Criterios de aceptación y oráculos mecánicos

Norma **KZ-PRM-01**: cada AC declara oráculo ejecutable. Captura en rojo (`oracle-red.log` bajo `persist_ref`) **antes** de cambios productivos de Ola 1.

| ID | Criterio | Oráculo mecánico |
|----|----------|-------------------|
| **AC-1** | Allow de `read`/`write`/`patch_state`/`validate` con permiso ordinario (`filesystem-ops`) | `cargo test -p execute-process --lib cerbero_di_rbac::` — tests `ac_aut328_allow_ordinary_*` |
| **AC-2** | `CERBERO_RBAC_DENIED` al pedir `seal` sin grant; allow de `seal` con `tool:sw-cycle-persist#seal` **y** con `allowed_ops` equivalente | mismos tests: `ac_aut328_deny_seal_without_grant`, `ac_aut328_allow_seal_with_hash_token`, `ac_aut328_allow_seal_with_allowed_ops` |
| **AC-3** | Deny fail-closed `CerberoDiCode::RbacDenied` + dead-letter; `action:crypto-broker` y allow por `context` del resto de proveedores intactos | `ac_aut328_deny_is_rbac_denied`; regresión `ac_r5_*`; test crypto-broker / filesystem-manager |
| **AC-4** | Entrada MCP `sw_cycle_persist`; allow ordinario del perfil default; deny fail-closed de `seal` (salvo `allow_seal`); deny `--tool` L115-117 | `cargo test -p sddia-workspace-server` — `ac_aut328_mcp_*` + regresión `entity_manager_denies` / argv `--tool` |
| **AC-5** | Reuso `resolve_native_capsule` + `invoke_skill`; `fs_*`/`git_*`/`run_check` gobernados; ELF único | tests de `tools/list` (siguen las 9 + `sw_cycle_persist`); búsqueda de invoke_skill con nombre `sw-cycle-persist`; `cerbero_allow_tool("curl") == false` |
| **AC-6** | Suite en verde | `cargo test -p execute-process -p sddia-workspace-server` |
| **AC-7** | Cápsulas saneadas; ELF canónico único de persist | `sddia-qa verify-compiled-capsules --json` → `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |

Captura roja mínima: tests/oráculos que fallen por `authorize_persist_operation` ausente, `seal` aún permitido con solo `filesystem-ops`, tool MCP `sw_cycle_persist` ausente en `tools/list`, y `--tool` (regresión ya verde; se registra).

## 9. Touchpoints

| Path | Rol |
|------|-----|
| `directories` execute-process → `SddIA/engine/execute-process/src/engine/cerbero_di_rbac.rs` | RBAC granular |
| `SddIA/engine/execute-process/src/engine/capsules.rs` | invoke-time gate |
| `SddIA/engine/execute-process/src/engine/capability_di_reactor.rs` | dead-letter / bind |
| `SddIA/tools/sddia-workspace-server/src/{cerbero,server,project,capsules}.rs` | aduana MCP |
| `directories.tools` → `sddia-workspace-server.md` + `index.md` | genoma vía entity-manager |
| `directories.evolution` + `Evolution_log.md` | diff material |
| `paths.featurePath` / `sw-cycle-persist-rbac-granular/{spec,plan,implementation,execution,validacion,oracle-red.log}` | cascada + rojo Ola 0 |

**Fuera de touchpoints:** crate/cápsula `sw-cycle-persist` (salvo consumo), `sddia-core`, DTOs v2, `execution-contexts.md`, `process/feature.md`, persistir `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` bajo `docs/`, `docs/todos/`, pares `.json` de este expediente, `docs/audits/AUT-328.md`.

## 10. Fuera de alcance

- Bifurcar el ELF o crear binario de sellado.
- Abrir `--tool` genérico vía `run_check`.
- Reabrir AUT-324 (contexto/ELF) o AUT-327 (DTOs/ops v2).
- Ampliar la matriz `execution-contexts.md`.
- Clasificar `reseal_validacion` como ordinaria.
- Cablear `cycle_persist` de librería a este RBAC (el motor sigue consumiendo el crate en proceso).
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## 11. Remisiones

| Ítem | Destino |
|------|---------|
| Clarificaciones | `clarify.md` (L-*) |
| Objetivos | `objectives.md` (O-AUT-328, O1–O7, AC-1…7) |
| Semilla | refine `50a4e524-97e9-4814-9fd4-4dcacc373832` / **AUT-328** |
| Tracker | `.SddIA/state/tracker-outbound/AUT-328.jsonl` |
| Prerrequisitos | `docs/fixes/aut-324/`, `docs/features/sw-cycle-persist-v2/` |
| Proceso | `directories.process_domain_roots` → `feature.md` |
| Norma | `directories.library_norms` → `features-documentation-pattern.md` |
| RBAC | `directories.norms` → `execution-contexts.md` |
| I/O cápsula | `capsule-json-io` 2.0 |
