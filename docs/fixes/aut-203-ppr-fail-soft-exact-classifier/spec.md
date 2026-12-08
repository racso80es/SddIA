---
feature_name: aut-203-ppr-fail-soft-exact-classifier
created: "2026-12-08"
process: bug-fix
phase: design
branch_name: fix/aut-203-ppr-fail-soft-exact-classifier
persist_ref: docs/fixes/aut-203-ppr-fail-soft-exact-classifier
document_id: PBI-CORE-PPR-FAIL-SOFT-EXACT-CLASSIFIER
tracker_ref: AUT-203
related:
  - AUT-182
  - AUT-178
  - AUT-136
execution_id: "922c2d07-1d25-4168-8f1a-522b11732493"
priority: high
effort_est: S
value_class: BLINDAJE
baseline_main: "624b81ef"
linear_body_fetch: unavailable
---

# Spec — AUT-203 PPR fail-soft exact classifier

## Misión

Corregir `is_ppr_fail_soft_friction` en `pull_request_review.rs` para que **nunca** marque fail-soft un fallo causal de `runtime_binary_parity` (`source_drift` / `elf_drift` / `live_drift` / `systemd_live_drift`), y sustituir el predicado genérico `e.contains("bridge")` por patrones **acotados** de fricción transitoria bridge/red. Vacunas `--lib` T1–T3 vía `sddia-qa run-cargo-test`.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `tracker_ref: AUT-203`, `document_id: PBI-CORE-PPR-FAIL-SOFT-EXACT-CLASSIFIER` |
| Semilla orquestador | OK — alcance T1–T3 + deny parity + bridge acotado |
| Issue Linear `AUT-203` | **No materializado** — Shell rechazado; binario `linear-tracker-adapter` ausente en `target/release`; WebFetch Linear fuera de allowlist. Diseño anclado a semilla + contraste de código en `baseline_main` `624b81ef`. |
| Código vivo | OK — `is_ppr_fail_soft_friction` L250–262; call site residual L927–933; mensajes Triaje L451–461; razones parity en `sddia-runtime-parity` L318–328 / L292 |

## Diagnóstico (causa raíz)

Contraste verificado sobre el árbol de trabajo alineado a `main` `624b81ef`.

| Pieza | Hecho |
|-------|--------|
| Clasificador | `is_ppr_fail_soft_friction` (L250–262): OR de substrings lowercase; incluye `e.contains("bridge")` sin ancla. |
| Call site | `residual_runner` en fases nativas PPR: `Err(e)` → `status=failed` + si clasificador true → `fail_soft: true` (L927–933). |
| Agregación | `ppr_prior_phases_clear` (L55–66) **ignora** fases `failed`/`blocked` con `fail_soft` → Triaje NO_APTO puede no bloquear promote/veredicto. |
| Mensaje causal | `tech_triage` emite `Triaje técnico: runtime_binary_parity no ok: […]` con stale reasons del tipo `{organ}:source_drift` / `:elf_drift` / `:live_drift` (L451–454). |
| Órgano | `LIVE_ORGANS` incluye `kalma2-bridge` → reason `kalma2-bridge:source_drift` **contiene** `"bridge"` → clasificador true. |
| Impacto | Drift binario causal se trata como fricción blanda L-FAILSOFT-OLA1; contradice AUT-182 (Triaje parity = bloqueo duro) y permite continuar cadena con `ppr_prior_phases_clear == true`. |

Cadena causal:

```text
Triaje técnico → runtime_binary_parity NO_APTO
  → Err("… runtime_binary_parity no ok: [\"kalma2-bridge:source_drift\", …]")
  → is_ppr_fail_soft_friction: contains("bridge") == true
  → phase_report.fail_soft = true
  → ppr_prior_phases_clear ignora el failed
  → promote / handoff pueden seguir como si Triaje no fuera causal
```

Test actual `ppr_fail_soft_friction_patterns` (L1126–1131) solo cubre timeout / `soft bridge evidence` / integrity formal; **no** vacuna el falso positivo `kalma2-bridge:*_drift`.

## Directrices (D1–D4)

| ID | Decisión |
|----|----------|
| **D1** | Deny-first: si el error normalizado contiene `runtime_binary_parity` **o** cualquiera de `source_drift` / `elf_drift` / `live_drift` (cubre `systemd_live_drift`) → `false` inmediato. Sin excepciones. |
| **D2** | Extirpar `e.contains("bridge")`. Permitir bridge **solo** con patrones acotados de fricción transitoria (lista cerrada abajo). |
| **D3** | Conservar el resto de tokens L-FAILSOFT-OLA1 no citados por el PBI (`timeout`, `timed out`, `rate limit`, `api`, `soft`, `lectura`, `evidence`, `network`, `temporarily`) salvo que un patrón bridge acotado los solape. No ampliar superficie fail-soft. |
| **D4** | Vacunas `--lib` T1–T3 filtrables; oráculo `sddia-qa run-cargo-test` (prohibido `--test` bash crudo como único gate). Actualizar/reemplazar `ppr_fail_soft_friction_patterns` para no mentir al contrato. |

## Solución

### L1 — Deny causal parity (AC-1)

Al inicio de `is_ppr_fail_soft_friction`:

```text
e := lowercase(err)
if e contains "runtime_binary_parity"
   || e contains "source_drift"
   || e contains "elf_drift"
   || e contains "live_drift":
    return false
```

Nota: `live_drift` como substring también deniega `systemd_live_drift` y `systemd_live_deleted` **no** — este último no es objetivo del PBI; no añadir deny extra fuera de semilla.

### L2 — Bridge acotado (AC-2)

Eliminar `|| e.contains("bridge")`. Sustituir por **lista cerrada** (cualquiera ⇒ true **tras** el deny de L1):

| Patrón acotado (lowercase) | Intento |
|----------------------------|---------|
| `soft bridge` | evidencia git soft + bridge (caso histórico del test) |
| `bridge evidence` | lectura evidencia bridge |
| `bridge timeout` / `bridge timed out` | timeout de bridge |
| `bridge network` | red hacia bridge |
| `github bridge` + (`timeout`\|`network`\|`temporarily`\|`rate limit`) | fricción API bridge GitHub (opcional compuesto; si se implementa, documentar en implementation) |

Mínimo obligatorio para verde T2: al menos `soft bridge` y/o `bridge evidence` de forma que `"soft bridge evidence"` siga siendo fail-soft **y** `"kalma2-bridge:source_drift"` **no** (ya cubierto por L1; además sin `contains("bridge")` genérico).

Prohibido: cualquier `contains("bridge")` suelto.

### L3 — Vacunas T1–T3 (AC-3)

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T1** | Mensaje con `runtime_binary_parity` + reason `kalma2-bridge:source_drift` (y variantes `elf_drift` / `live_drift` / `systemd_live_drift`) | `is_ppr_fail_soft_friction == false` |
| **T2** | Fricción transitoria: `"soft bridge evidence"`, `"GitHub API timeout"`, y al menos un caso `bridge network`/`bridge timeout` si se añade el patrón | `== true` |
| **T3** | Causal no-parity ya cubierto: `"Triaje técnico formal: verify-process-integrity falló"`; y un string con organ `kalma2-bridge` **sin** tokens deny ni patrones acotados (p. ej. solo nombre de órgano en contexto no listado) **no** debe activar fail-soft por el mero token `bridge` | `== false` para integrity; organ-solo sin patrón acotado → `false` |

Oráculo de ejecución (fase Tekton/Argos; no inventar aquí):

```text
sddia-qa run-cargo-test -- -p execute-process --lib is_ppr_fail_soft
# o filtro equivalente ppr_fail_soft / fail_soft_friction
→ 0 fallos
```

Higiene: KA-TOR-01 + `0` rutas `.SddIA/` en diff `origin/main...HEAD` si el gate aplica.

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Nunca fail-soft ante `runtime_binary_parity` / `source_drift` / `elf_drift` / `live_drift` (incl. vía `kalma2-bridge:…`). | T1 |
| **AC-2** | Sin `contains("bridge")` genérico; solo patrones acotados; fricción soft-bridge legítima sigue soft. | T2 + review L250+ |
| **AC-3** | Integrity formal y organ-bridge sin patrón acotado no son soft; suite `--lib` verde vía `sddia-qa`. | T3 + comando filtrado |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/pull_request_review.rs` | Reescribir `is_ppr_fail_soft_friction` (deny L1 + bridge L2); tests T1–T3 (sustituir/ampliar `ppr_fail_soft_friction_patterns`). |
| `SddIA/engine/execute-process/src/engine/residual_runner.rs` | **Sin cambio** (call site ya correcto; el defecto es el predicado). |
| `SddIA/sddia-runtime-parity/src/lib.rs` | **Sin cambio** (razones canónicas son el estímulo correcto). |

## Fuera de alcance

- Cambiar semántica de `ppr_prior_phases_clear`, promote, o emisión `qa-attestation` (cubierto por AUT-182).
- Retirar/alterar tokens fail-soft no listados (`api`, `soft`, `evidence`, …) salvo colisión demostrada en T*.
- Mutar genoma process/skill; semillas `docs/todos/`.
- Compilar/instalar `linear-tracker-adapter` solo para releer el issue (opcional post-diseño).

## Riesgos / no-regresión

- Tras L1, todo Triaje con stale `*_drift` colapsa agregación (deseado; alinear con AUT-182).
- Si algún error transitorio legítimo incluye la subcadena `live_drift` / `source_drift`, quedará hard-fail — improbable; no añadir allowlist sin refine-item.
- Test histórico `"soft bridge evidence"` debe permanecer verde vía L2 + token `soft`/`evidence` existentes.

## Dependencias

- AUT-182 — Triaje `runtime_binary_parity` NO_APTO no debe degradarse a fricción blanda.
- Feature `radamanto-process-threshold-rehab` — origen L-FAILSOFT-OLA1 (intención: API/timeout/soft-bridge, no parity).

## Evidencia locked

`is_ppr_fail_soft_friction` L250–262; residual fail_soft L927–933; `ppr_prior_phases_clear` L55–66; tech_triage parity Err L445–461; `sddia-runtime-parity` reasons L292 / L318–328; test L1126–1131; baseline `624b81ef`; `document_id` `PBI-CORE-PPR-FAIL-SOFT-EXACT-CLASSIFIER`; Linear body **unavailable** en esta sesión.
