---
feature_name: man-59-capsule-json-io-v2-defaults
created: "2026-12-01"
process: refactorization
purpose: Estabilización D-IO1..D-SEAL — erradicar fricciones INPUT_VALIDATION y LINEAR_TRANSPORT vía capsule-json-io v2, defaults deterministas, list_issues<=20 y seal-capsules acotado al diff
branch_name: refactor/man-59-capsule-json-io-v2-defaults
persist_ref: docs/refactor/man-59-capsule-json-io-v2-defaults
tracker_ref: MAN-59
execution_id: "90309f92-8b45-42f4-bcbf-f5bc046d0275"
status: clarificado
mayeuta_verdict: ok
norm_ref: features-documentation-pattern
---

# Clarificación — man-59-capsule-json-io-v2-defaults

## Origen

- Canal tracker: **MAN-59**. Proceso runtime: `refactorization`.
- Semilla operativa: *Erradicar INPUT_VALIDATION y LINEAR_TRANSPORT: envelopes capsule-json-io v2 unificados en sddia-io, defaults deterministas en execute-process, paginación list_issues ≤ 20 en linear-tracker-adapter, --seal-capsules acotado al diff activo.*
- `workspace-init` executed; rama `refactor/man-59-capsule-json-io-v2-defaults`; `persist_ref` bajo `docs/refactor/`.
- Dependencia consumida (no reabrir): cimiento MAN-57 (`SddIA/contracts/`, `sddia-io` envelope/DTO) y norma `SddIA/norms/capsule-json-io.md` schemaVersion `2.0`.

## Evidencia viva (estado pre-refactor)

| Hecho | Lectura |
|-------|---------|
| `INPUT_VALIDATION` | Emitido por `execute-process` `core/resolver.rs::validate_process_inputs` cuando faltan keys obligatorias no listadas en `DEFAULTABLE` / `RUNTIME_INJECTED`. |
| `LINEAR_TRANSPORT` | Código opaco de `linear-tracker-adapter` ante HTTP no-auth/rate-limit, fallo de post o body no-JSON (`graphql_post`). |
| `list_issues` | `first = req.unwrap_or(20).min(100)` → default 20 pero **techo 100**. |
| `--seal-capsules` | `capsule_seal::run_batch` recorre **todo** el inventario indexado (tools/skills/daemons + LIVE_ORGANS) salvo filtro opcional `names`. |
| I/O cápsulas | `sddia-io` ya expone `read_capsule_json_from_args` / `SddiaResponse` / fail-fast TTY; no todas las superficies invocadoras/defaults del orquestador lo consumen de forma homogénea. |

## Decisiones estabilizadas (`D-IO1` .. `D-OUT`)

- **D-IO1 (envelope unificado):** Toda lectura/escritura JSON de cápsulas tocadas por este refactor pasa por helpers de `SddIA/sddia-io` alineados a `capsule-json-io` v2.0 (`meta.schemaVersion="2.0"`, precedencia `--request-file` → `SDDIA_CAPSULE_REQUEST` → `SDDIA_SKIP_STDIN` → fail-fast TTY → stdin). Prohibido reintroducir parsers ad hoc de stdin/TTY en las superficies del alcance. No se crea un segundo crate de I/O.
- **D-DEF (defaults deterministas):** Antes de `validate_process_inputs`, `execute-process` aplica un mapa **determinista** de defaults derivados del contexto de ejecución (p. ej. `persist_ref`, `branch_name`, `base_branch`, campos ya semilla/workspace-init) de modo que **no** se emita `INPUT_VALIDATION` por ausencia de claves que el runtime puede completar. Las claves verdaderamente irrecuperables siguen fallando cerrado; el código `INPUT_VALIDATION` no se borra del vocabulario, se **erradica su recurrencia** por defaults incompletos.
- **D-PAGE (paginación ≤ 20):** En `linear-tracker-adapter` `list_issues`, el parámetro `first` queda con default **20** y techo duro **20** (sustituye `.min(100)`). Valores >20 se clampean a 20 (fail-soft clamp documentado en respuesta/tests); no se permite página >20 hacia GraphQL.
- **D-LIN (LINEAR_TRANSPORT):** Se reduce la superficie que dispara `LINEAR_TRANSPORT` por payload/listados excesivos y por I/O no homologado. Se conserva el código para fallos genuinos de transporte/HTTP/JSON. No se reescribe la taxonomía completa de errores Linear en este ciclo; no se toca auth/rate-limit (`LINEAR_AUTH_REJECTED` / `LINEAR_RATE_LIMITED`).
- **D-SEAL (seal acotado al diff):** `--seal-capsules` **sin** `names` explícitos deriva el conjunto a sellar del **diff activo** de la rama de trabajo (universo `origin/<base>...HEAD` y/o porcelain del worktree vía `skill:git-manager` / helpers ya existentes en el orquestador), mapeando paths bajo crates de cápsula (`SddIA/tools|skills|daemons|…`) → nombre de cápsula. Si el diff no toca ninguna cápsula → `count_ok=0`, éxito vacío (no inventario completo). `names: [...]` permanece como escape hatch explícito. Prohibido el barrido total del inventario como default.
- **D-OUT (fuera de alcance):**
  - Reabrir MAN-57 / MAN-58 / Imprenta base.
  - Migración masiva de todas las cápsulas del monorepo a `sddia-io` fuera de las superficies necesarias para cerrar los ACs.
  - Cambiar producto GraphQL Linear más allá del techo `first≤20` y del uso de envelope v2.
  - Escribir semillas Kaizen bajo `docs/todos/` (solo `agent:cumulo` / evento `Kaizen_Alert_Required`).
  - Git raw; solo `skill:git-manager`.

## Asunciones

- Base de comparación del diff activo: `origin/main` (o `base_branch` del proceso si está materializado); paths untracked del worktree de la rama cuentan si forman parte del sellado operativo local.
- Provider tracker: Linear (`MAN-59`); sin ficheros nuevos en `docs/todos/pending|done/`.
- Documentación de fase: un `.md` por acción con frontmatter (`features-documentation-pattern`).

## Preguntas abiertas

- Ninguna bloqueante. Detalle de helper exacto de enumeración diff→cápsula y de la tabla ampliada de defaults se fija en `spec.md` / `plan.md` sin reabrir D-IO1..D-SEAL.

## Bloqueadores

- Ninguno documental. Rama y `persist_ref` ya inicializados.

## Veredicto

`mayeuta_verdict: ok`. Alcance estabilizado para Dedalo.
