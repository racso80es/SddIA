---

feature_name: aut-354
process: refactorization
tracker_ref: AUT-354
execution_id: "815d72b6-dc5c-4922-8598-32e4e5464d0f"
---
# Implementación — AUT-354

## Resumen
Retiro de atajos ELF `invoke_git_manager*` y spawn directo en `telegram_fallback`; enrutamiento por `sddia_aduana::invoke_capability` con Cerbero contexto de cápsula, fallback WASM→nativo git-manager en aduana, peaje anidado sin PEC y ámbito `run_process`.

## Cambios por área

### sddia-aduana
- `invoke_capability.rs`: gate Cerbero cápsula si `requester_policies` no vacías; `DefaultCapsuleRuntime` con fallback `GIT_MANAGER_NATIVE_FALLBACK_MARKERS`; tests AUT-354 RBAC/fallback/toll.
- `cerbero_di_rbac.rs`: `validate_capsule_context_rbac`, `read_capsule_context_policies`.
- `execution_telemetry_peaje.rs` (test): `install_ports_for_test` en `provider_usage_from_runtime_response` (aislamiento).

### execute-process
- `capsules.rs`: `skill_git_invoke` / `skill_git_invoke_for` vía fachada; unwrap `"cápsula sin salida"` → `"git-manager sin salida"`.
- `process_invoke_scope.rs`: ámbito thread-local policies/peaje.
- `mod.rs`: `ProcessInvokeGuard` en `run_process`.
- `handlers/telegram_fallback.rs`: `CapabilityKind::Tool`, `prefer_wasm: false`.
- `workspace_init.rs`: `path_in_scope` tolera familias fractales / `.SddIA` por peaje anidado.
- 10 módulos migrados a `skill_git_invoke[_for]`.
- `aut354_oracles.rs`: AC-1, AC-3 (excl. crate `tests/`), unwrap.

## Pruebas ejecutadas
`RUSTFLAGS="-Dwarnings" CARGO_TARGET_DIR=SddIA/target cargo test --manifest-path SddIA/Cargo.toml -p sddia-aduana -p execute-process -p sddia-qa -p sddia-invoke --lib` — ver `oracle-green.log`.

Sellado `execute-process`, `sddia-qa`, `sddia-invoke` release+debug; KA-TOR-01 42/42 stale 0.