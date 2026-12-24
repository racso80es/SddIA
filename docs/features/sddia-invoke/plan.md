---
feature_name: sddia-invoke
created: "2026-12-24"
updated: "2026-12-24"
process: feature
branch_name: feat/sddia-invoke
persist_ref: docs/features/sddia-invoke
pbi_ref: AUT-340
document_id: PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN
execution_id: "99f6961d-999f-48a5-aa68-36d042d3ec28"
refinement_execution_id: "841f4a71-b48a-41c3-aad6-ffb0deccbc4f"
norm_ref: features-documentation-pattern
agent_planificador: dedalo
target_executor: tekton
phase: execution
status: tekton-t0-t4-done
phases:
  - id: T0-ola0-red-oracles
    status: done
    intent: Baseline hermético, crate ausente, default-members sin sddia-invoke, oracle-red.log
  - id: T1-crate-workspace
    status: done
    intent: Alta crate sddia-invoke + default-members + Cargo.lock; deps AC-1
  - id: T2-cli-inputs-nft
    status: done
    intent: Parser CLI, precedencia inputs, NFT-ready mínimo, tests unitarios
  - id: T3-dispatch-facade
    status: done
    intent: Mapeo invoke_capability, prefer-native, salida capsule-json-io, contrato CLI
  - id: T4-seal-ka-tor-manifest
    status: done
    intent: Build debug+release, sello, AC-3, AC-4, docs forja
rbac_ok: true
scope: "Binario sddia-invoke sobre invoke_capability; sin execute-process; sddia-io intacto; CLI orquestador conservado"
tracker_channel: ".SddIA/state/tracker-outbound/AUT-340.jsonl"
---

# Plan / Blueprint — sddia-invoke

Blueprint ejecutable para **Tekton**. Entrada: `objectives.md`, `clarify.md` (L-*), `spec.md` v1.0.0 (**AUT-340** / **PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN**).

Una tarea ≈ un commit vía `skill:git-manager`. Tekton marca forja en `execution.md`. Alcance = Motor Ola 1 **(3/4)**. **No** reabrir laudos `L-*`. Git exclusivamente `skill:git-manager`. Oráculos `sddia-qa` / cargo canónico vía `skill:shell-executor`.

## Viabilidad RBAC

| Cápsula | ¿Permitida? |
|---------|-------------|
| `skill:filesystem-manager` | sí |
| `skill:shell-executor` | sí (`sddia-qa run-cargo-test`, build `-p`, gates) |
| `skill:git-manager` | sí — **única** vía Git (**L-GIT**) |
| `action:execute-process` → seal-capsules | sí — post-forja (**L-SEAL**) |
| entity-manager mutando genoma / taxonomía | **no** — este PBI no crea genoma de cápsula |

**Prohibido:** path-dep a `execute-process`; mutar `SddIA/sddia-io`; retirar flags del orquestador; SDK DLT; TODOs bajo `docs/todos/`; `--workspace` en `release`; hardcodear recuento de binarios; rutas absolutas de host en JSON de gates.

---

## Fases declarativas

```yaml
phases:
  - name: "T0 Ola 0 baseline y oráculos"
    intent: "Registrar git status + ausencia de sddia-invoke + default-members + baseline verify/manifest + run-cargo-test -p sddia-invoke (rojo) → oracle-red.log. Cero cambios productivos."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - name: "T1 crate y workspace"
    intent: "Alta SddIA/engine/sddia-invoke (Cargo.toml + main.rs mínimo) y registro default-members. Oráculo AC-1 lectura de manifiesto."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - name: "T2 CLI, inputs y NFT-ready"
    intent: "parse_cli, exclusión, precedencia inputs, nft_ready §7 spec.md, tests unitarios."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - name: "T3 dispatch fachada y contrato CLI"
    intent: "Mapeo InvokeCapabilityRequest, stub CapabilityDispatch, stdout capsule-json-io, tests contrato binario."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor"]
  - name: "T4 sello KA-TOR manifiesto y cierre forja"
    intent: "Build debug+release -p sddia-invoke, seal, AC-2/3/4, implementation.md + execution.md."
    delegates_to: ["agent:tekton", "skill:git-manager", "skill:filesystem-manager", "skill:shell-executor", "action:execute-process"]
```

---

## T0 — Ola 0 (**KZ-PRM-01** / AC-1…AC-4 baseline)

| # | Entregable | Detalle |
|---|------------|---------|
| T0.1 | Baseline hermético | `skill:git-manager` `status`; anotar porcelain; ausencia de `.events` / `orchestration` / `telemetry` / `_lab` en raíz si aplica el ritual de `execution.md` |
| T0.2 | Hueco vivo | `fs_list SddIA/engine` sin `sddia-invoke`; lectura `SddIA/Cargo.toml` `default-members` sin `engine/sddia-invoke` |
| T0.3 | Oráculos rojos | `sddia-qa run-cargo-test --json -- -p sddia-invoke` (package inexistente); `verify-compiled-capsules --json` y `capabilities-manifest --json` **sin** slug `sddia-invoke` |
| T0.4 | `oracle-red.log` | Captura bajo `docs/features/sddia-invoke/oracle-red.log`. **Cero** mutación de código productivo |

**Commit** (`git-manager`): `docs(sddia-invoke): capture ola0 red oracles` (solo log + nota en `execution.md` si el ritual lo exige).

---

## T1 — Crate y `default-members` (**L-CRATE** / **L-WS** / **L-DEPS** / AC-1)

| # | Entregable | Detalle |
|---|------------|---------|
| T1.1 | `SddIA/engine/sddia-invoke/Cargo.toml` | deps §2.2 de `spec.md`; **0** `execute-process` |
| T1.2 | `src/main.rs` (+ `lib.rs` mínimo) | binario que compile; KA-TOR exige `main.rs` |
| T1.3 | `SddIA/Cargo.toml` | `default-members` += `"engine/sddia-invoke"` |
| T1.4 | `SddIA/Cargo.lock` | lock actualizado |
| T1.5 | Oráculo AC-1 | lectura de manifiesto; `git diff -- SddIA/sddia-io/` vacío |

**Commit:** `feat(engine): add sddia-invoke crate and workspace member`.

---

## T2 — CLI, inputs y NFT-ready (**L-CLI** / **L-NFT** / **D-CLI** / **D-IO-IN** / **D-NFT** / AC-2)

| # | Entregable | Detalle |
|---|------------|---------|
| T2.1 | `parse_cli` | cuatro kinds excluyentes; `--prefer-native`; flags desconocidos fail-closed |
| T2.2 | inputs | `--inputs-file` XOR `--inputs` XOR fallback `sddia_io::read_capsule_json_from_args`; objeto JSON obligatorio |
| T2.3 | `nft_ready` | slug kebab; genoma opcional; passthrough si `SddIA/nfts` ausente; 0 SDK DLT |
| T2.4 | Tests unitarios | kinds, exclusión, inputs, nft TempDir |

**Commit:** `feat(sddia-invoke): parse cli inputs and nft-ready identity`.

---

## T3 — Dispatch y contrato CLI (**L-FACADE** / **D-PREFER** / **D-OUT** / **D-PORTS** / **D-TEST** / AC-2)

| # | Entregable | Detalle |
|---|------------|---------|
| T3.1 | Mapeo request | `prefer_wasm = !prefer_native`; `process_name = Some("sddia-invoke")`; policies vacías; `find_repo_root` |
| T3.2 | Delegación | productivo llama `sddia_aduana::invoke_capability`; **no** reimplementar `.env` / KA-TOR / Cerbero / peaje; **no** `install_ports` |
| T3.3 | Salida | Ok → `result.body` + `exit_code`; Err/CLI → JSON `sddia-io`; **sin** `OrchestratorEnvelope` |
| T3.4 | Stub + contrato | `CapabilityDispatch` de test; spawn `CARGO_BIN_EXE_sddia-invoke` para errores CLI; cubrir `--prefer-native` en stub |
| T3.5 | Oráculo AC-2 | `sddia-qa run-cargo-test --json -- -p sddia-invoke` verde |

**Commit:** `feat(sddia-invoke): dispatch governed invoke_capability facade`.

---

## T4 — Sello, KA-TOR, manifiesto y docs (**L-SEAL** / **L-CAPSULE** / **L-MANIFEST** / **L-DA2** / AC-3 / AC-4)

| # | Hecho | Verificación |
|---|--------|----------------|
| T4.1 | Congelar + tests | clippy/`run-cargo-test -p sddia-invoke` **antes** de release `-p` |
| T4.2 | Build selectivo | `CARGO_TARGET_DIR=SddIA/target cargo build --manifest-path SddIA/Cargo.toml -p sddia-invoke` en **debug y release**; **PROHIBIDO `--workspace`** |
| T4.3 | Seal | `execute-process --seal-capsules --inputs '<JSON inline>'` (`write_genome: false`, `write_witness: true`; **nunca** ruta de fichero) |
| T4.4 | KA-TOR-01 | `SDDIA_ALLOW_STALE_RUNTIME=0 sddia-qa verify-compiled-capsules --json` — `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`, inventario incluye `sddia-invoke` (**sin** número mágico) |
| T4.5 | F4 | `capabilities-manifest --json` contiene slug `sddia-invoke`; 0 DA-2; exit 0 |
| T4.6 | Diff IO + orquestador | `git diff -- SddIA/sddia-io/` vacío; `execute-process` CLI sin diff de flags |
| T4.7 | Docs forja | `implementation.md`, `execution.md` (sin literales prohibidos). **No** escribir `validacion.md` (`KZ-PRM-06`) |

**Commit(s):** `build(sddia-invoke): seal debug and release capsules` y docs de forja vía `skill:git-manager`.

---

## Orden de ejecución Tekton

```text
T0 → T1 → T2 → T3 → T4
```

- `T0` bloquea cualquier mutación productiva (`KZ-PRM-01`).
- `T1` deja el crate descubrible y el manifiesto AC-1.
- `T2` cierra parser/NFT sin spawn.
- `T3` exige T2 (CLI estable) y cierra AC-2.
- `T4` exige T1–T3 verdes; reseal; AC-3/AC-4.

### Secuencia de build obligatoria (T4 — sin `--workspace`)

1. **Congelar y validar debug:** tests `-p sddia-invoke` (`file_name.len() <= 128` B).
2. **Detectar stale:** `SDDIA_ALLOW_STALE_RUNTIME=0 SddIA/target/release/sddia-qa verify-compiled-capsules --json`.
3. **Build `-p sddia-invoke` debug y release** — PROHIBIDO `--workspace`.
4. **Resellar** con JSON inline (`write_genome: false`, `write_witness: true`).
5. **KA-TOR-01** — igualdad binarios/crates; stale/missing 0; success true; incluye `sddia-invoke`.
6. **capabilities-manifest** — slug presente; 0 DA-2.
7. **Docs:** `implementation.md` / `execution.md`; handoff a Argos.

No adelantar el tajo 4/4. No materializar KM en `docs/todos/`.

## Criterios de salida del blueprint

- AC-1…AC-4 según `spec.md` / `objectives.md`.
- Laudos L-MISSION, L-OLA, L-CRATE, L-DEPS, L-IO, L-CLI, L-FACADE, L-NFT, L-ORCH-KEEP, L-SEAL, L-CAPSULE, L-MANIFEST, L-TESTS, L-DEP, L-DA2, L-TRACKER, L-GIT, L-WS respetados.
- Mecanismos D-CLI, D-IO-IN, D-PREFER, D-OUT, D-PORTS, D-NFT, D-TEST cerrados en `spec.md`.
- Sin Kaizen TODOs desde Tekton.
- Tracker: **AUT-340** / documento **PBI-CORE-MOTOR-OLA1-SDDIA-INVOKE-BIN**.

## Riesgos y mitigaciones

| Riesgo | Mitigación |
|--------|------------|
| Reimplementar Aduana en `main.rs` | Delegación única `invoke_capability` (**L-FACADE**) |
| Arrastrar `execute-process` «por el parser» | Parser manual + deps §2.2 (**L-DEPS**) |
| `--nft` bloqueado porque `SddIA/nfts` no existe | Passthrough de genoma ausente + identidad de slug (**D-NFT**) |
| Tests CLI que spawnean ELF reales | Stub `CapabilityDispatch` + contrato de errores (**D-TEST**) |
| Puertos Noop dejan peaje incompleto | Aceptado en 3/4; no instalar puertos de orquestador (**D-PORTS**) |
| Olvidar `default-members` | T1.3 (**L-WS**) |
| KA-TOR rojo por no sellar debug/release | T4 build ambos perfiles (**L-SEAL**) |
| Número mágico de binarios | Igualdad `binary_count == crate_count` (**L-CAPSULE**) |
| Mutar `sddia-io` para `--inputs-file` | Consumir API actual + strip BOM en el crate nuevo (**L-IO**) |
| Retirar CLI del orquestador | **L-ORCH-KEEP**; tajo 4/4 fuera |
| Abs host en manifiesto | Gate DA-2 de F4; mensajes con tokens relativos (**L-DA2**) |
