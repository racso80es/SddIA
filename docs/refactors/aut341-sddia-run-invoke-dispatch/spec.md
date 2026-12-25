---
feature_name: aut341-sddia-run-invoke-dispatch
created: "2026-12-25"
process: refactorization
base: "0573b26d"
scope: "Despacho sddia-run.sh --skill|--tool|--action|--nft hacia sddia-invoke; execute-process conserva CLI de proceso y retrocompat --tool|--action via sddia-aduana"
branch_name: refactor/aut341-sddia-run-invoke-dispatch
persist_ref: docs/refactors/aut341-sddia-run-invoke-dispatch
tracker_ref: AUT-341
pbi_ref: AUT-341
execution_id: "44646ba9-19b9-4536-af28-e11e74f70d3c"
agent: dedalo
phase: diseno-refactor
norm_ref: features-documentation-pattern
---

# Spec — aut341-sddia-run-invoke-dispatch (AUT-341)

## S1. Resolucion de `sddia-invoke`

`_sddia_resolve_invoke` en `SddIA/scripts/common/sddia_shell_lib.sh`:

- Candidatos: `SddIA/target/release/sddia-invoke` y `SddIA/target/debug/sddia-invoke`.
- ELF nativo obligatorio (`_sddia_is_native_elf`).
- `SDDIA_ALLOW_STALE_RUNTIME` inactivo → preferir release si ambos existen.
- `SDDIA_ALLOW_STALE_RUNTIME` activo → preferir el mtime mas reciente.
- Override opcional `SDDIA_INVOKE_BIN` solo si el ELF es nativo y vive bajo la raiz del repo; pin foraneo se descarta.

Exporta `SDDIA_INVOKE_BIN`.

## S2. Despacho en `sddia-run.sh`

Orden:

1. `_sddia_discard_foreign_orchestrator_pin`
2. Si argv contiene `--process|--forge|--emit-shell-env|--parse-frontmatter` → `execute-process` (aunque coexista un flag de capacidad).
3. Si argv contiene `--skill|--tool|--action|--nft` (forma `--flag` o `--flag=`) → `sddia-invoke "$@"`.
4. Resto (incluido stdin JSON de proceso) → `execute-process`.

## S3. Retrocompat `execute-process`

- `--tool`: `run_tool_cli` construye `InvokeCapabilityRequest { kind: Tool }` y llama `sddia_aduana::invoke_capability`; stdout = `body` JSON; exit = `exit_code`.
- `--action`: conserva `OrchestratorEnvelope`. Handler nativo via `invoke_action` si `try_run_native` devuelve `Some`; si no, `invoke_capability` kind Action y se proyecta `data` o body al envelope.
- `--skill` / `--nft` siguen ausentes en el CLI de `execute-process` (L-ORCH-KEEP de AUT-340).

## S4. Tests

Ampliar `sddia_run_wrapper_tests.rs`:

- resolucion invoke preferente release con gate stale off
- despacho `--tool|--skill|--action|--nft` hacia fixture `sddia-invoke`
- `--process` permanece en fixture `execute-process`
- `execute-process --tool` sigue aceptando el flag (no `argumento desconocido`)

Oraculos mecanicos:

| AC | Oraculo |
|----|---------|
| AC-1 | tests wrapper + smoke `./sddia-run.sh --skill` deja de emitir `argumento desconocido: --skill` |
| AC-2 | `./sddia-run.sh --process accept-pr` sigue en validacion de inputs; `--parse-frontmatter` operativo |
| AC-3 | `execute-process --tool` / `--action` no regresan a flag desconocido; tests `--lib` |
| AC-4 | `RUSTFLAGS=-Dwarnings cargo test --manifest-path SddIA/Cargo.toml -p execute-process -p sddia-invoke -p sddia-qa --lib` |
| AC-5 | `sddia-qa verify-compiled-capsules --json` invariante KA-TOR-01 |

## S5. Prohibido

- Diff en `SddIA/sddia-io`, `lancedb-memory-adapter`, `invoke_git_manager*`
- Handlers nuevos, deps nuevas en `execute-process/Cargo.toml`
- `--workspace` en build/test de este ciclo
