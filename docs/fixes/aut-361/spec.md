---
feature_name: aut-361
created: "2026-12-30"
process: bug-fix
phase: design
branch_name: fix/aut-361
persist_ref: docs/fixes/aut-361
pbi_ref: AUT-361
tracker_ref: AUT-361
execution_id: "0602923e-c337-4077-9139-0bbe644cb99f"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-346
  - AUT-166
  - AUT-169
  - arquitectura-llm-tiers
impacts_doc: false
dedalo_verdict: ok
---

# Spec — AUT-361: `-f` headless sin MCP y `--model` de despacho en `run_cli`

Entrada: `objectives.md` (misión inyectada, cuerpo completo) + semilla de runtime **BUG-RT-1 / AUT-361** + canal tracker `.SddIA/state/tracker-outbound/AUT-361.jsonl`. PersistKind::Fix → `docs/fixes/aut-361` (`sw_cycle_persist` `resolve_persist_ref` kind `bug-fix` slug `aut-361` → `canonical: docs/fixes/aut-361`, `legacy_alias: false`).
Este `spec.md` más `plan.md` son el contrato de Tekton. Hay blueprint porque el arreglo cubre dos defectos acoplados en la prótesis (`-f` con `use_mcp` false; `--model` de despacho) y la actualización de la vacuna AUT-346 que hoy prohíbe `--model` en `run_cli`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — rama `fix/aut-361`, `persist_ref`, `execution_id`, misión completa. |
| Semilla runtime AUT-361 | OK — `kalma2-agent-runtime-cursor.py` omite `-f` con `use_mcp` false (Shell Rejected en git-manager) y no pasa `--model` en `run_cli` con fallback silencioso a `composer-2.5`. |
| Canal Linear AUT-361 | `.SddIA/state/tracker-outbound/AUT-361.jsonl` registra refine (2026-12-30T15:06Z) y lifecycle `bug-fix` (15:08Z). Cuerpo del issue **no** materializado como fichero local `AUT-361`. |
| MCP `sw_cycle_persist` | `persist_ref: docs/fixes/aut-361`, `legacy_alias: false`. |
| MCP `git_status` | `?? docs/fixes/aut-361/` |
| `SddIA/core/cumulo.paths.json` | OK — `fixPath=docs/fixes`. |
| `.SddIA/project.md` | OK — `tracker.provider: linear`. |
| `.SddIA/llm-runtime.local.json` | OK — `active_provider: antigravity`; `providers.cursor.models.reasoning: claude-opus-5-5`; `providers.antigravity.models.reasoning: gemini-4-neon`. |
| `kalma2-agent-runtime-cursor.py` `run_cli` L1580-1591 | OK — `_ensure_mcp_cli_flags` (añade `-f`) **solo** si `use_mcp`. |
| mismo, `_ensure_mcp_cli_flags` L491-504 | OK — comentario: «sin `-f` → tools rechazadas»; MCP exige `--approve-mcps` y `-f`. |
| mismo, `_ensure_noninteractive_agent_flags` L556-567 | OK — sin MCP añade `--trust`; `-f` cuenta como ya no-interactivo, pero `--trust` **no** sustituye a `-f`. |
| mismo, `run_agent_phase` L2299-2314 | OK — `resolved_model = resolve_phase_model(doc)`; CLI: comentario «no se inventa `--model`»; `run_cli(...)` sin modelo. SDK sí recibe `resolved_model`. |
| mismo, `resolve_phase_model` L602-619 | OK — ignora `doc["resolved_model"]`; fallback `SDDIA_AGENT_RUNTIME_MODEL` o `composer-2.5`. |
| `agent_runtime.rs` payload L2364-2371 | OK — inyecta `resolved_model` Rust (DI: env `SDDIA_LLM_MODEL_*` / `SDDIA_LLM_TIER_*` / `llm-runtime.local.json`). |
| `agent_runtime.rs` L1763-1768 | OK — el entry de fase **prefiere** `data.resolved_model` del stdout Python sobre el id Rust. |
| `test_kalma2_runtime_llm_usage.py` `test_run_cli_and_resolve_cli_argv_have_no_model_flag` | OK — vacuna AUT-346: `run_cli` sin parámetro de modelo y fuente sin `--model`. |
| Workspaces vivos AUT-358 `fa04abf6-…` y AUT-359 `f73bce0e-…` | OK — Dedalo `thinking_profile: reasoning`; `backend: cli`; `resolved_model: composer-2.5`; `usage` sin `model` (L-SEAL). |
| Oráculos de Diseño | `llm_profile_high_is_injected_in_payload` → 1 passed. `aut346` → 4 passed. `verify-compiled-capsules --json` → `success: true`, `binary_count: 42`, `crate_count: 42`, `stale_count: 0`, `missing_count: 0`. `python3` tests → `CERBERO_DENY` en MCP `run_check` (Tekton los corre vía `skill:shell-executor`). |

Carga Dedalo: `cumulo.paths.json` leído (SSOT topológico); `features-documentation-pattern` v1.3.0 + proceso `bug-fix` v1.4.4 como pack activo; RBAC Tekton (`ecosystem-evolution`, `filesystem-ops`, `source-control`, `system-operations`) cubre `skill:filesystem-manager`, `skill:git-manager` y `skill:shell-executor`. Requisitos mecanizables: no escala a Mayeuta.

## Problema

La prótesis `kalma2-agent-runtime-cursor.py` lanza `cursor-agent`/`agent` en AGENT_PHASE. Hay dos fugas independientes en el mismo spawn CLI.

### Fuga A — `-f` solo con MCP

`run_cli` construye argv con `resolve_cli()` (que añade `--trust` si falta). Después:

```text
if use_mcp:
    cmd = _ensure_mcp_cli_flags(cmd)   # --approve-mcps + -f
    cmd = _ensure_workspace_flag(cmd, cwd)
```

`use_mcp` es verdadero solo si hay `project_root` **y** lista `mcp_servers` no vacía. El motor inyecta `mcp_servers` cuando hay `project_root` y comando de runtime. En el camino **sin** MCP (`use_mcp` false: payload sin `project_root`/`mcp_servers`, smokes, lab, CHAT_STREAM wake) el argv queda con `--trust` y **sin** `-f`/`--force`.

El propio helper documenta que sin `-f` las tools se rechazan. En host no interactivo, `--trust` cubre Workspace Trust; Auto-review de Shell sigue denegando invocaciones (p. ej. git-manager por Shell) y el transcript queda `Rejected`. git-manager como evidencia nativa de la prótesis (`_invoke_git_manager_status`) no usa Shell; el defecto golpea al **agente** cuando trabaja en repo local (`cwd = repo_root`) y pide Shell.

### Fuga B — `--model` ausente y fallback silencioso

Rust resuelve el modelo de fase y lo pone en el payload AGENT_PHASE (`resolved_model`). Python **no lee** ese campo. Calcula `resolve_phase_model(doc)` con `llm_profiles` × `SDDIA_LLM_TIER_*` y, si esas env faltan, cae a `composer-2.5`. Luego:

```text
# CLI: no se inventa --model (L-RESOLVE-SURFACE). El id queda en handoff para auditoría.
run_cli(cwd, prompt, phase, use_mcp=..., timeout_secs=...)
```

El CLI, sin `--model`, usa su default (`composer-2.5`). El sobre Python emite `resolved_model: composer-2.5`. El motor, al preferir `data.resolved_model` del stdout, **pisa** el id Rust. Evidencia viva: fases Dedalo `reasoning` de AUT-358 y AUT-359 cierran con `resolved_model: composer-2.5` aunque `llm-runtime.local.json` declara reasoning distinto de `composer-2.5`. `usage` no sella `model` (L-SEAL AUT-346 correcto): el fallback es de **despacho**, no de telemetría.

L-RESOLVE-SURFACE (clarify arquitectura-llm-tiers / AUT-346) documentó la degradación «CLI sin `--model`» para no sellar un id local. AUT-361 corrige el despacho: el CLI debe recibir el id ya resuelto. L-SEAL permanece: `usage.model` solo si el terminal CLI lo verifica.

## Reproducción (locked)

1. `fs_read` de `run_cli` L1580-1591: `-f` solo dentro de `if use_mcp`.
2. `fs_read` de `_ensure_mcp_cli_flags` L491-504 y `_ensure_noninteractive_agent_flags` L556-567: `--trust` no añade `-f`.
3. `fs_read` de `run_agent_phase` L2299-2314: CLI sin `--model`; SDK sí pasa modelo.
4. `fs_read` de `resolve_phase_model` L602-619: no consulta `doc["resolved_model"]`; fallback `composer-2.5`.
5. `fs_read` de `agent_runtime.rs` L2364-2371 y L1763-1768: payload trae id Rust; el entry prefiere el del wrapper.
6. `fs_read` de phase_reports AUT-358 / AUT-359: Dedalo reasoning → `resolved_model: composer-2.5`, `usage` sin `model`.
7. `fs_read` de `test_run_cli_and_resolve_cli_argv_have_no_model_flag`: hoy exige ausencia de `--model`.
8. Vacuna roja Ola 0: mock `subprocess.run` con `use_mcp=False` → argv sin `-f`; `run_agent_phase` CLI con payload `resolved_model` distinto de `composer-2.5` → argv sin `--model` y sobre `composer-2.5`.

Ola 0 captura este rojo **antes** de mutar producto.

## Causa raíz

| Pieza | Hecho verificado |
|-------|------------------|
| `-f` | Acoplado a `_ensure_mcp_cli_flags`; el camino `use_mcp` false no lo llama |
| `--trust` | No-interactivo de Workspace Trust; no autoriza Shell/tools que exigen force |
| `use_mcp` | `project_root` y `mcp_servers` no vacíos; false → prompt «cwd = repo_root» y Shell del agente |
| `--model` | Guarda L-RESOLVE-SURFACE en el spawn CLI; SDK ya despacha modelo |
| Resolución Python | `resolve_phase_model` ignora el id Rust del payload |
| Fallback | Default `composer-2.5` si faltan `SDDIA_LLM_TIER_*` |
| Sobre | Python emite su fallback; Rust L1763-1768 lo adopta como `resolved_model` de fase |
| Sello | L-SEAL no copia el id local a `usage.model`; el defecto no es de peaje |

## Directrices (D1–D10)

| ID | Decisión |
|----|----------|
| **D1** | Extraer `_ensure_headless_force_flag(parts)`: si argv0 basename ∈ {`cursor-agent`,`agent`} y no hay `-f` ni `--force`, insertar `-f` (misma posición relativa que hoy: antes de `--print` si existe). Idempotente. Custom CLI: no-op. |
| **D2** | `run_cli` llama D1 **siempre**, con `use_mcp` true o false. `_ensure_mcp_cli_flags` conserva `--approve-mcps` y puede seguir insertando `-f` (D1 lo hace idempotente). `--workspace` sigue solo con `use_mcp`. `--approve-mcps` **no** se añade cuando `use_mcp` es false. |
| **D3** | `_ensure_noninteractive_agent_flags` puede seguir añadiendo `--trust` si no hay `-f`/`--force`/`--yolo`. Tras D1+D2, AGENT_PHASE CLI de `cursor-agent`/`agent` lleva `-f`. CHAT_STREAM wake (`run_cli` sin MCP) también recibe `-f` vía D2. `resolve_infer_cli` / CHAT_STREAM infer **no** cambian en este PBI. |
| **D4** | Nueva resolución de despacho `resolve_dispatch_model(doc) -> str`: (1) `doc["resolved_model"]` string no vacío; (2) si no, `resolve_phase_model(doc)` (tier × `SDDIA_LLM_TIER_*` × fallback vigente). El id de despacho **no** se copia a `usage.model`. |
| **D5** | `run_cli` acepta `model: str \| None = None`. Si `model` no vacío y argv0 ∈ {`cursor-agent`,`agent`} y `--model` no está ya en argv, insertar `--model` y el id. Custom CLI: no insertar. `resolve_cli` y `_ensure_structured_output_flags` siguen sin hornear un modelo. |
| **D6** | `run_agent_phase` usa D4 para CLI **y** SDK. CLI: `run_cli(..., model=dispatch)`. SDK: `run_sdk(..., dispatch)` (ya existía el canal `model_id`). Sobre éxito/fallo: `data.resolved_model` = id de despacho (el mismo que se pasó). Prohibido emitir `composer-2.5` cuando el payload trajo otro id. |
| **D7** | L-SEAL AUT-346 intacto: `seal_verified_llm_attrs` nunca lee `resolve_phase_model` ni el id de despacho. Peaje `aut346_*` intacto. `usage.model` solo literal verificado del terminal. |
| **D8** | Actualizar `test_run_cli_and_resolve_cli_argv_have_no_model_flag`: `resolve_cli` / `_ensure_structured_output_flags` siguen sin `--model`; `run_cli` **sí** acepta modelo y, con mock de `subprocess.run`, el argv de `cursor-agent` contiene `--model` y el id. Conservar el resto de tests AUT-169/AUT-346 de sello. |
| **D9** | Vacunas nuevas prefijo `aut361_`, unittest, 0 red, 0 Cursor live. Nombres ≤ 128 B. Fichero preferido: `SddIA/scripts/tools/test_kalma2_runtime_aut361.py` (o ampliar `test_kalma2_runtime_timeout.py` si Tekton unifica; no romper timeout/verdict). MOCK AGENT_PHASE no inventa spawn ni usage. |
| **D10** | Radio: solo prótesis Python + tests Python + docs persist. **0 B** `agent_runtime.rs`, peaje, `sddia-io`, genoma. Cero `docs/todos/`. `impacts_doc: false`. Git sólo `skill:git-manager`. No rebuild KA-TOR-01 de crates (script no es ELF). `verify-compiled-capsules` debe seguir `success: true` / `stale_count: 0`. |

Mapa locked post-fix:

| Entrada | Resultado |
|---------|-----------|
| `run_cli(..., use_mcp=False)` + `cursor-agent` | argv contiene `-f`; no exige `--approve-mcps` |
| `run_cli(..., use_mcp=True)` | argv contiene `-f` y `--approve-mcps` (como hoy) |
| payload `resolved_model: claude-opus-5-5` (u otro id) | CLI recibe `--model` ese id; sobre emite ese id |
| payload sin `resolved_model`; `resolve_phase_model` → id de tier/fallback | `--model` ese id; no spawn silencioso sin flag |
| argv ya trae `--model X` | no duplicar; no pisar X |
| custom CLI | ni `-f` ni `--model` inventados |
| L-SEAL tokens sin `model` en terminal | `usage` sin `model`; no copiar el id de despacho |
| SDK | sigue recibiendo el id de despacho D4 |

## Solución

### Ola 0 — oráculo en rojo (antes de mutar producto)

Tekton materializa `{persist_ref}/oracle-red.log` con evidencia **real**:

1. `fs_read` `run_cli` L1580-1591, flags MCP L491-504, spawn L2299-2314, `resolve_phase_model` L602-619.
2. `fs_read` phase_reports AUT-358 o AUT-359: Dedalo `resolved_model: composer-2.5`.
3. Vacuna roja añadida **primero**: mock `subprocess.run`; `run_cli(use_mcp=False)` hoy → argv sin `-f`; llamada AGENT_PHASE simulada con payload `resolved_model` ≠ `composer-2.5` hoy → argv sin `--model`.

Queda prohibido mutar el cuerpo productivo de `run_cli` / `run_agent_phase` hasta capturar ese rojo. Añadir el test en rojo forma parte de Ola 0.

### L1 — `-f` headless independiente de MCP (AC-1)

1. Helper D1.
2. `run_cli` aplica D1 siempre; D2 conserva flags MCP.

### L2 — `--model` de despacho (AC-2, AC-3)

1. D4 consume payload Rust.
2. D5/D6 pasan `--model` y alinean el sobre.
3. D7 L-SEAL intacto. D8 actualiza la vacuna AUT-346 de argv.

### L3 — Vacunas (AC-4, AC-5)

| Vacuna | Oráculo |
|--------|---------|
| `aut361_run_cli_use_mcp_false_adds_force` | mock `subprocess.run`; `use_mcp=False`; argv0 `cursor-agent` → `-f` presente |
| `aut361_run_cli_use_mcp_true_keeps_approve_and_force` | `use_mcp=True` → `-f` y `--approve-mcps` |
| `aut361_run_cli_passes_model_flag` | `model="claude-opus-5-5"` → argv contiene `--model` y ese id |
| `aut361_dispatch_prefers_payload_resolved_model` | doc con `resolved_model` ≠ fallback → D4 devuelve el del payload |
| `aut361_envelope_does_not_overwrite_payload_model` | helper/sobre: id de despacho = payload; ≠ `composer-2.5` si el payload no lo era |
| `aut361_custom_cli_skips_force_and_model` | argv0 `my-custom-cli` → sin `-f` ni `--model` añadidos |
| regresión sello | `test_kalma2_runtime_llm_usage.py` (salvo el caso D8 reescrito) |
| regresión timeout | `test_kalma2_runtime_timeout.py` `test_run_cli_preserves_stdout_stderr_on_timeout` |

Comandos (Tekton; MCP Cerbero deniega `python3` en `run_check` — usar `skill:shell-executor`):

```text
python3 SddIA/scripts/tools/test_kalma2_runtime_aut361.py
python3 SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py
python3 SddIA/scripts/tools/test_kalma2_runtime_timeout.py
SddIA/target/release/sddia-qa run-cargo-test --json -- -p execute-process --lib aut346
SddIA/target/release/sddia-qa verify-compiled-capsules --json
```

## Criterios de aceptación

| ID | Criterio | Oráculo mecánico |
|----|----------|------------------|
| **AC-1** | Con `use_mcp` false, el argv CLI de `cursor-agent`/`agent` incluye `-f` (o `--force` ya presente). `--approve-mcps` no se añade en ese camino. | Vacuna `aut361_run_cli_use_mcp_false_adds_force`. Ola 0: hoy falta `-f`. |
| **AC-2** | `run_cli` pasa `--model` con el id de despacho cuando argv0 es `cursor-agent`/`agent`. | Vacuna `aut361_run_cli_passes_model_flag`. |
| **AC-3** | El id de despacho prefiere `doc.resolved_model` no vacío. El sobre `data.resolved_model` coincide con el id despachado. Un payload con id ≠ `composer-2.5` no cierra con fallback `composer-2.5`. | Vacunas `aut361_dispatch_prefers_payload_resolved_model`, `aut361_envelope_does_not_overwrite_payload_model`. |
| **AC-4** | L-SEAL: `usage.model` no se rellena con el id de despacho. Peaje `aut346_*` verde. Custom CLI no recibe flags inventados. Timeout de `run_cli` conserva stdout/stderr. | tests llm_usage (D8) + `aut346` + `aut361_custom_cli_skips_force_and_model` + timeout existente. |
| **AC-5** | Vacunas `aut361_` verdes; cero mutación Rust/genoma/`docs/todos/`; `verify-compiled-capsules --json` `success: true` / `stale_count: 0`. | unittest D9; porcelain git-manager; verify-compiled-capsules. |

## Fuera de alcance

- Mutar `agent_runtime.rs` (el payload ya inyecta `resolved_model`; el arreglo es consumo Python).
- Relajar L-SEAL o sellar el id de despacho en `usage.model` / ledger.
- Cambiar `active_provider` de instancia o el adapter antigravity.
- Añadir `--model` a `resolve_infer_cli` / CHAT_STREAM infer.
- Abrir Shell/git crudo o git-manager como tool.
- Reescribir genoma `bug-fix`.
- Semillas Kaizen bajo `docs/todos/`.
- Reescribir `{persist}/_agent_handoff.md`.
- Bypass `SDDIA_SKIP_HOOKS` / `SDDIA_LAB_ALLOW_DIRTY` / `SDDIA_LAB_SKIP_PPR_ATTESTATION_ACCEPT`.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/scripts/tools/kalma2-agent-runtime-cursor.py` | D1–D6 |
| `SddIA/scripts/tools/test_kalma2_runtime_aut361.py` | vacunas `aut361_*` (nuevo) |
| `SddIA/scripts/tools/test_kalma2_runtime_llm_usage.py` | D8: el caso que prohibía `--model` en `run_cli` |
| `docs/fixes/aut-361/` | `oracle-red.log` en Ola 0; resto en fases posteriores |

**Conservar:** L-SEAL; `--output-format stream-json`; `--trust` como no-interactivo; flags MCP (`--approve-mcps`, `--workspace`) cuando `use_mcp`; `_invoke_git_manager_status` nativo; peaje AUT-346; timeout/verdict tests.

## Impacto en Documentación

- `impacts_doc: false`. El contrato vivo es la prótesis + esta spec.
- Efecto observable: fases CLI posteriores despachan el id Rust/tier y el sobre deja de anunciar `composer-2.5` por fallback. No se reescribe la spec AUT-346 (sello); el spawn CLI sí deja de obedecer L-RESOLVE-SURFACE en lo tocante a omitir `--model`.

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | **AUT-361** / BUG-RT-1 |
| Sello Filtro A (no copiar id local a usage) | **AUT-346** |
| Shell Rejected / MCP headless | **AUT-166** |
| Captura usage stream-json | **AUT-169** |
| Tiers / L-RESOLVE-SURFACE histórico | arquitectura-llm-tiers |
| Oráculo primero | `KZ-PRM-01` / `features-documentation-pattern` |

## Nota canal Linear

Cuerpo del issue **AUT-361** no materializado como fichero local (ni `AUT-361` ni `item.refined.md` de este ciclo en persist). El canal único leído es `.SddIA/state/tracker-outbound/AUT-361.jsonl`. Diseño anclado en semilla inyectada + `objectives.md` + evidencia de árbol + phase_reports AUT-358/359 + tests Rust de regresión corridos en Diseño.

## Veredicto Dedalo

`dedalo_verdict: ok` — blueprint mecanizable (talla S); handoff a Tekton vía `plan.md`.
