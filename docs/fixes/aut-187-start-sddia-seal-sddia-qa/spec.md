---
feature_name: aut-187-start-sddia-seal-sddia-qa
created: "2026-12-07"
process: bug-fix
phase: design
branch_name: fix/aut-187-start-sddia-seal-sddia-qa
persist_ref: docs/fixes/aut-187-start-sddia-seal-sddia-qa
document_id: PBI-CORE-START-SDDIA-SEAL-SDDIA-QA
tracker_ref: AUT-187
related:
  - MAN-52
  - AUT-186
execution_id: "830dc9f8-6dff-445c-85a5-c10a669a52d9"
priority: high
effort_est: S
value_class: FRICCION
---

# Spec — AUT-187 `start-sddia` re-sella `release_pkgs ∩ LIVE_ORGANS`

## Misión

Cerrar el hueco de ignición: `_ensure_orchestrator` en `start-sddia.sh` compila órganos vivos en `--release` pero no re-sella sus testigos `.sha256`, dejando `elf_drift` (p. ej. `sddia-qa:elf_drift`) tras merges que recompilan esas cápsulas.

## Diagnóstico (causa raíz)

| Pieza | Hecho |
|-------|--------|
| Sitio | `start-sddia.sh` → `_ensure_orchestrator` |
| Build | `release_pkgs` incluye, entre otros, `iota-publish-relay`, `telegram-watcher`, `github-bridge-watcher`, `email-watcher`, `sddia-qa` |
| Seal actual | Tres invocaciones `--seal-capsules` (`write_genome:false`, `write_witness:true`) con `names` que **no** cubren esos cinco |
| SSOT órganos | `sddia_runtime_parity::LIVE_ORGANS` (MAN-52) |
| Intersección | `release_pkgs ∩ LIVE_ORGANS` sellados hoy: `execute-process`, `kalma2-bridge`, `event-watcher`. **Faltan:** `sddia-qa`, `iota-publish-relay`, `telegram-watcher`, `github-bridge-watcher`, `email-watcher` |
| Fuera de build | `sddia-workspace-server` ∈ `LIVE_ORGANS` pero **∉** `release_pkgs` → fuera del predicado AC-1 de esta ignición (sigue cubierto por `sync-live-organs.sh`) |
| Síntoma | Tras merge/recompilación de `sddia-qa` (u otro faltante): ELF nuevo + testigo viejo → `sddia-qa:elf_drift` / paridad stale |

Cadena causal:

```text
cargo build --release -p sddia-qa (vía release_pkgs)
  → ELF release fresco
  → --seal-capsules sin "sddia-qa" en names
  → .sha256 residual
  → assess / verify → sddia-qa:elf_drift
```

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | Toda cápsula de `release_pkgs ∩ LIVE_ORGANS` debe aparecer en la **unión** de `names` de las invocaciones `--seal-capsules` de `_ensure_orchestrator`, con `profile:release`, `write_genome:false`, `write_witness:true`. |
| **D2** | Materializar el cierre de los cinco faltantes en una invocación dedicada (cuarto batch) o ampliando un batch existente; preferible **batch dedicado** con comentario explícito (órganos vivos residuales de `release_pkgs`) para no mezclar con skills DCC ni con el primer peaje del orquestador. |
| **D3** | **No** añadir `sddia-workspace-server` a `release_pkgs` en este fix (fuera de AC-1). El ritual `sync-live-organs.sh` permanece SSOT del set completo de 9. |
| **D4** | Vacuna `--lib` estática: parsea `start-sddia.sh`, extrae el array `release_pkgs` y la unión de `names` en JSON de `--seal-capsules`, y aserta `release_pkgs ∩ LIVE_ORGANS ⊆ sealed_names`. Sin ejecutar la ignición completa. |
| **D5** | Higiene: `sddia-qa run-cargo-test`; KA-TOR-01 limpio; 0 DA-2. Sin semillas en `docs/todos/` desde Tekton/Argos. |

## Solución

### L1 — Re-sello de órganos vivos residuales (AC-1)

En `start-sddia.sh` / `_ensure_orchestrator`, tras los sellados existentes y con `rel_ep` ejecutable:

```text
--seal-capsules --inputs '{
  "profile":"release",
  "write_genome":false,
  "write_witness":true,
  "names":[
    "sddia-qa",
    "iota-publish-relay",
    "telegram-watcher",
    "github-bridge-watcher",
    "email-watcher"
  ]
}'
```

- Conservar política WARN parcial (no abortar ignición por sello parcial), alineada con los otros batches.
- No tocar `write_genome` (DA-2 / genoma intacto).
- No cambiar la lista `release_pkgs` salvo bug demostrado ajeno a este PBI.

### L2 — Vacuna `--lib` de inclusión (AC-2)

| ID | Sitio propuesto | Caso | Expectativa |
|----|-----------------|------|-------------|
| T1 | `SddIA/sddia-runtime-parity` (tests; SSOT `LIVE_ORGANS`) **o** módulo hermético en `execute-process` si el peaje de deps lo exige | Leer `start-sddia.sh` desde raíz de repo | Parse OK de `release_pkgs=(...)` y de todos los `--seal-capsules` / `"names":[...]` |
| T2 | Mismo | `for name in release_pkgs ∩ LIVE_ORGANS` | `name ∈ unión(sealed_names)` |
| T3 | Mismo | Oráculo negativo documentado en comentario/fixture local si aplica | Si se elimina un name del seal (regresión), T2 falla |

Notas de implementación:

- Reutilizar `LIVE_ORGANS` del crate `sddia-runtime-parity` (no duplicar la lista de 9 en el test).
- Parser tolerante a espacios/newlines del bash array y a JSON inline de una línea (formato actual del script).
- Preferir crate de paridad: el invariante es de contrato LIVE_ORGANS ↔ ignición, no de lógica del orquestador.

### L3 — Higiene (AC-3)

- Oráculo: `sddia-qa run-cargo-test` sobre el crate de la vacuna (y cualquier crate tocado).
- KA-TOR-01: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`.
- 0 violaciones DA-2 en el diff de la rama.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | Toda cápsula de `release_pkgs ∩ LIVE_ORGANS` re-sellada en arranque (`write_genome:false`, `write_witness:true`), en particular: `sddia-qa`, `iota-publish-relay`, `telegram-watcher`, `github-bridge-watcher`, `email-watcher`. | Lectura de `start-sddia.sh` + T2 |
| AC-2 | Vacuna `--lib` verifica `release_pkgs ∩ LIVE_ORGANS ⊆` unión de `names` en `--seal-capsules` de `start-sddia.sh`. | T1–T3 verdes vía `sddia-qa run-cargo-test` |
| AC-3 | Oráculo `sddia-qa run-cargo-test`; KA-TOR-01 limpio; 0 DA-2. | Evidencia en `validacion.md` (fase posterior; **no** inventar aquí) |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `start-sddia.sh` | Cuarto (o ampliado) `--seal-capsules` con los cinco órganos faltantes; comentario de jurisdicción. |
| `SddIA/sddia-runtime-parity/src/lib.rs` (tests) **o** fichero de test hermano en ese crate | Vacuna T1–T3 parseando `start-sddia.sh`. |
| `SddIA/sddia-runtime-parity/Cargo.toml` | Solo si hace falta dep de test (p. ej. regex); evitar deps nuevas si basta `std` + `LIVE_ORGANS`. |

## Fuera de alcance

- Forjar genoma / blueprint de proceso nuevo (`plan.md` blueprint **no** requerido).
- Añadir `sddia-workspace-server` a `release_pkgs` o a sellos de ignición.
- Cambiar `sync-live-organs.sh`, `runtime_recycle`, o expansión transitiva de AUT-186.
- Relajar KA-TOR / DA-2 / `SDDIA_ALLOW_STALE_RUNTIME`.
- Semillas Kaizen en `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).
- Reescritura íntegra de `_agent_handoff.md`.
- Ejecutar ignición completa como prueba de diseño (fase Dedalo = diseño documental).

## Riesgos / no-regresión

- Sello parcial ya es WARN: no endurecer a fail-closed en esta PBI sin evidencia de producto.
- El parser de la vacuna debe anclarse a `_ensure_orchestrator` / el script real para no pasar con fixtures inventados fuera del repo.
- No reordenar batches existentes salvo necesidad; minimizar diff en JSON ya sellados (execute-process / skills DCC).
- Tras el fix, un arranque real debería eliminar `elf_drift` de los cinco; **no** afirmar KA-TOR verde en fase Diseño.

## Dependencias

- MAN-52 — `LIVE_ORGANS` / ritual `sync-live-organs.sh` / paridad runtime.
- AUT-186 — recycle/seal post-merge; este fix cierra el **arranque** (`start-sddia`), complementario al peaje post-merge.

## Blueprint

**No aplica.** Corrección acotada en script de ignición + vacuna `--lib` sobre SSOT existente; sin forja de entidad `process` ni genoma nuevo. Checklist Tekton vive arriba; **no** se materializa `plan.md` de blueprint en esta fase.
