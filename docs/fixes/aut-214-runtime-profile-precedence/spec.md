---
feature_name: aut-214-runtime-profile-precedence
created: "2026-12-10"
process: bug-fix
phase: design
branch_name: fix/aut-214-runtime-profile-precedence
persist_ref: docs/fixes/aut-214-runtime-profile-precedence
document_id: PBI-CORE-RUNTIME-PROFILE-PRECEDENCE
tracker_ref: AUT-214
related:
  - AUT-188
  - AUT-198
  - AUT-204
execution_id: "6c6e23ce-d211-4f92-b74e-7560242fd942"
priority: high
effort_est: S
value_class: BLINDAJE
---

# Spec — AUT-214 Precedencia `compiled_capsules.profiles`

## Misión

Alinear la resolución de `execute-process` y `sddia-qa` con `compiled_capsules.profiles` de `SddIA/core/cumulo.paths.json` (`["release","debug"]`): primer ELF existente gana; `debug` solo como fallback. Extirpar preferencia por `mtime` y el hardcode `debug`→`release` que dispara `execute-process:live_drift` y ejecuta sondas/aduanas con `sddia-qa` debug.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `tracker_ref: AUT-214`, `document_id: PBI-CORE-RUNTIME-PROFILE-PRECEDENCE` |
| Semilla orquestador | OK — síntomas, repro, AC-1…AC-3 |
| `cumulo.paths.json` | OK — `compiled_capsules.profiles: ["release","debug"]` |
| Código vivo | OK — `resolve_execute_process_elf` L449–464; `qa_bin` L151–159; `resolve_sddia_qa_bin` L529–540; patrón SSOT `capsule_paths::load_compiled_capsule_roots` |
| Issue Linear `AUT-214` | No re-fetch en esta fase — diseño anclado a semilla refinada Mayeuta |

## Diagnóstico (causa raíz)

| Pieza | Hecho |
|-------|-------|
| Orquestador daemon | `resolve_execute_process_elf` (comentario F-DEP-07): si existen ambos ELF, elige `debug` cuando `mtime(debug) > mtime(release)`. |
| Paridad | `check_organ` / `assess_runtime_binary_parity` comparan live ELF vs witness **release**. Live = debug fresco → `execute-process:live_drift` falso positivo. |
| Vitalidad | `qa_bin` itera `debug` luego `release`; fallback path hardcodeado a `debug`. |
| Aduanas DCC | `resolve_sddia_qa_bin` misma inversión `debug`→`release`. |
| SSOT ya correcto | `capsule_paths::resolve_capsule_native_legacy` (sin lab mock) itera `roots.profiles` en orden cumulo; **no** se usa en los tres sitios defectuosos. |

Cadena causal:

```text
cargo build --release -p execute-process  → witness release vigente
cargo test / cargo build (debug)         → target/debug/execute-process mtime posterior
resolve_execute_process_elf              → selecciona debug (mtime)
check_organ(live=debug, witness=release) → execute-process:live_drift
```

```text
release/sddia-qa sano + debug/sddia-qa presente
  → qa_bin / resolve_sddia_qa_bin → debug
  → system-vitality-probe / aduanas DCC ejecutan perfil no canónico
```

Test actual `resolve_execute_process_elf_skips_older_debug` solo cubre el caso “debug más viejo → release”; **no** vacuna el caso defectuoso (debug más nuevo → debe seguir siendo release).

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | Precedencia = orden de `compiled_capsules.profiles` (fallback default `["release","debug"]` si falta/vacío el array). Primer path `native_root/{profile}/{name}` que exista como fichero. **Prohibido** `mtime` como criterio de selección. |
| **D2** | `resolve_execute_process_elf` en `sddia-daemon-runtime` lee profiles (+ `native_root` si está) desde `SddIA/core/cumulo.paths.json` del `repo` (mismo contrato que `load_compiled_capsule_roots`). No añadir dependencia a crate `execute-process`. Eliminar uso de `elf_mtime` en esta función (borrar helper si queda sin callers). |
| **D3** | `qa_bin` y `resolve_sddia_qa_bin` delegan en el mismo orden de perfiles vía `capsule_paths::load_compiled_capsule_roots` (o helper local que itere `roots.profiles` → `sddia-qa`). **No** aplicar la inversión `SDDIA_LAB_MOCK_OUTBOUND` de `resolve_capsule_native_legacy` a estos resolvers (AC exige release primero también en lab/test). |
| **D4** | Vacunas unitarias AC-3: ambos perfiles presentes con `debug` mtime estrictamente posterior → siempre `release`; solo `debug` → fallback `debug`; solo `release` → `release`; ninguno → `None`/`Err`. Actualizar/reemplazar `resolve_execute_process_elf_skips_older_debug`. |
| **D5** | Alcance cerrado a los tres sitios del PBI. Sin mutar genoma process/skill; sin semillas `docs/todos/`; sin cambiar semántica de anclaje `source_sha256`/witness. |

## Solución

### L1 — `resolve_execute_process_elf` (AC-1)

Pseudocódigo:

```text
roots := load_compiled_capsule_profiles(repo)
         // native_root default repo/"SddIA/target"
         // profiles default ["release","debug"]
for profile in roots.profiles:
  p := roots.native_root / profile / "execute-process"
  if p.is_file(): return Some(p)
return None
```

- Extirpar rama `(true, true)` basada en `elf_mtime`.
- Doc-comment: precedencia SSOT `compiled_capsules.profiles`; revoca F-DEP-07 por mtime.

### L2 — `qa_bin` + `resolve_sddia_qa_bin` (AC-2)

Misma iteración sobre `sddia-qa`:

- `qa_bin`: devolver primer hit; si ninguno, path canónico del **primer** profile (p. ej. `…/release/sddia-qa`) para el mensaje de ausencia — no hardcodear `debug` como path fantasma.
- `resolve_sddia_qa_bin`: primer hit → `Ok`; ninguno → `Err` con mensaje de compile existente (ajustar path citado a perfil primario si aparece en el literal).

Preferible factorizar un `fn resolve_native_bin(repo, name) -> Option<PathBuf>` privado compartido en `phase_capsules` / reexport desde `capsule_paths` **sin** lab-invert, y que `qa_bin` lo use (o duplicar el bucle de 5 líneas si factorizar cruza módulos sin ganancia).

### L3 — Vacunas (AC-3)

| ID | Módulo | Estímulo | Expectativa |
|----|--------|----------|-------------|
| **T1a** | `sddia-daemon-runtime` | release + debug (debug mtime +90s) | path termina en `release/execute-process` |
| **T1b** | idem | solo debug | `debug/execute-process` |
| **T1c** | idem | solo release / ninguno | release / `None` |
| **T2a** | `system_vitality` (`qa_bin`) | ambos; debug más nuevo | `release/sddia-qa` |
| **T2b** | idem | solo debug | `debug/sddia-qa` |
| **T3a** | `phase_capsules` (`resolve_sddia_qa_bin`) | ambos; debug más nuevo | `Ok(…/release/sddia-qa)` |
| **T3b** | idem | solo debug / ninguno | `Ok(debug)` / `Err` |

Fixtures: tempdir + `cumulo.paths.json` mínimo con `compiled_capsules.profiles: ["release","debug"]` donde el loader lo exija; tocar ELF con `set_modified` como el test actual.

Oráculo (fase Tekton/Argos; no inventar éxito aquí):

```text
sddia-qa run-cargo-test -- -p sddia-daemon-runtime --lib resolve_execute_process_elf
sddia-qa run-cargo-test -- -p execute-process --lib qa_bin
sddia-qa run-cargo-test -- -p execute-process --lib resolve_sddia_qa
# filtros exactos a anotar en execution.md tras materializar nombres de test
```

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `resolve_execute_process_elf` respeta `profiles` (`release` antes que `debug`); sin preferencia mtime. | T1a–T1c |
| **AC-2** | `qa_bin` y `resolve_sddia_qa_bin` resuelven `sddia-qa` con el mismo orden SSOT. | T2* + T3* + review |
| **AC-3** | Con ambos perfiles y debug más reciente → siempre release; debug solo si release ausente. | T1a+T2a+T3a + fallbacks |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/sddia-daemon-runtime/src/lib.rs` | Reescribir `resolve_execute_process_elf`; loader mínimo profiles/`native_root`; tests T1*; retirar `elf_mtime` si huérfano. |
| `SddIA/engine/execute-process/src/engine/handlers/system_vitality.rs` | `qa_bin` por profiles; tests T2*. |
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | `resolve_sddia_qa_bin` por profiles; tests T3*. |
| `SddIA/engine/execute-process/src/engine/capsule_paths.rs` | Opcional: exponer helper `resolve_native_bin_by_profiles` **sin** lab-invert si reduce duplicación; no cambiar comportamiento de `resolve_capsule_native_legacy` lab. |

## Fuera de alcance

- `hook_common.sh` / scripts bash que citen `target/debug/sddia-qa` en documentación de genoma.
- Inversión lab de `resolve_capsule_native_legacy` para otras cápsulas.
- Cambiar witness/parity algorithms, `LIVE_ORGANS`, o sellado `start-sddia`.
- Mutación genoma / `docs/todos/` / Linear body rewrite.

## Riesgos / no-regresión

- Callers daemon/bridge que asumían “debug fresco gana” pasarán a release canónico (deseado; alinea con parity).
- Tests de fixtures que solo materializan `target/debug/sddia-qa` siguen verdes vía fallback T2b/T3b.
- Si `profiles` en cumulo se reordenara a `["debug","release"]`, el runtime seguiría el SSOT (correcto); vacunas deben leer/afirmar el orden del fixture, no hardcodear ciego sin documentar el default de instancia.

## Dependencias

- AUT-188 / AUT-198 / AUT-204 — lineage runtime/parity (contexto; no bloquean diseño).
- Patrón `capsule_paths` / laudo L-PROFILE-BLIND (orden de búsqueda).

## Evidencia locked

`resolve_execute_process_elf` L449–464 + test L567–582; `qa_bin` L151–159; `resolve_sddia_qa_bin` L529–540; `cumulo.paths.json` `compiled_capsules.profiles`; `check_organ` live_drift L324–329 (`sddia-runtime-parity`); `document_id` `PBI-CORE-RUNTIME-PROFILE-PRECEDENCE`.

## plan.md

No emitido — fix quirúrgico S sin blueprint de proceso; `spec.md` basta como contrato Tekton.
