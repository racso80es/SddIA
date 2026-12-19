---
feature_name: aut-287
created: "2026-12-19"
process: bug-fix
phase: design
branch_name: fix/aut-287
persist_ref: docs/fixes/aut-287
pbi_ref: AUT-287
tracker_ref: AUT-287
execution_id: "804d3cbd-5c9a-4025-af34-9c3e5b6186d7"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - AUT-120
friction:
  - ENV_DOTENV_SHELL_HAZARD
---

# Spec — AUT-287: endurecer `gate_env_dotenv_shell_hazard` (espacio/tab sin comillas)

Entrada: `objectives.md` + semilla orquestador + código vivo en `gate_env_dotenv_shell_hazard.rs` + contrato documental de `.dev/.env.example` (AUT-120).
Fix quirúrgico en el gate estático de `sddia-qa`. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; `bug-fix` no exige plan; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / `persist_ref` / `execution_id` / `branch_name` / proceso alineados |
| Semilla orquestador | OK — detectar valores con espacios o tabs **sin comillas** en ficheros `.dev/.env*` **sin** ejecutar `source` |
| Código vivo | OK — anclas abajo; tipado en HEAD de diseño (`fix/aut-287`) |
| Precedente / contrato | OK — AUT-120 (gate + comentario en `.dev/.env.example`: «espacios… entrecomillar») |
| `plan.md` | **No emitido** — 1 touchpoint (`gate_env_dotenv_shell_hazard.rs`) + vacunas; sin proceso nuevo |

Nota MCP 1×N: `fs_*` materializa bajo el `project_root` del piloto. Este `spec.md` se proyecta a `docs/fixes/aut-287` (PersistKind::Fix). No editar `_agent_handoff.md`.

## Problema

El gate `sddia-qa gate-env-dotenv-shell-hazard` escanea estáticamente valores dotenv y rechaza metacaracteres de shell **sin comillas**, pero **no** trata el espacio ni el tab como hazard.

Estado tipado (pre-fix):

| Pieza | Hecho verificado |
|-------|------------------|
| `SHELL_META` | Solo `\| & ; < > $ \` \n \r` — **sin** `' '` ni `\t`. |
| `value_has_shell_hazard` | Si el valor está entrecomillado → `false`; si no, busca `$()` o chars de `SHELL_META`. |
| `parse_dotenv_line` / `scan_dotenv_file` | Correctos para el flujo estático; no ejecutan shell ni `source`. |
| `.dev/.env.example` (comentario AUT-120) | Documenta que valores con **espacios** deben entrecomillarse — el gate **no** lo impone. |
| Tests actuales | Cubren pipe sin comillas y metachar entrecomillado; **cero** casos espacio/tab. |

Cadena defectuosa:

```text
KEY=hello world          # o KEY=hello\tworld
  → parse_dotenv_line OK
  → strip_quotes → quoted=false, inner="hello world"
  → value_has_shell_hazard → false   ★ hueco
  → scan_repo / CLI → ok=true (falso verde)

# Si alguien hace source/. sobre .env (ya prohibido por kind shell-source-dotenv),
# el word-split / reinterpretación del valor no citado es el riesgo residual que
# el gate dotenv debía atenuar en origen — hoy no lo detecta para whitespace.
```

## Reproducción (locked)

```text
# Oráculo unitario (crate sddia-qa / módulo gate_env_dotenv_shell_hazard)
# 1) Fixture .dev/.env.example con:
#      BAD=hello world
#      TAB=hello\tworld
#      OK="hello world"
# 2) Pre-fix: scan_repo → violation_count=0 (falso verde) para BAD/TAB
# 3) Post-fix: BAD y TAB → kind dotenv-unquoted-metachar (o kind dedicado);
#    OK quoted → sin violación
# CLI (regresión no-invasiva):
#   sddia-qa gate-env-dotenv-shell-hazard --json
#   # no debe ejecutar source; escaneo fs + parse línea a línea
```

Anclas (Tekton ancla a símbolos; líneas = tipado al diseño):

| Zona | Rol |
|------|-----|
| `SHELL_META` ≈L9 | ★ Extender o complementar con whitespace hazard |
| `strip_quotes` ≈L32–41 | Contrato: valor citado completo → no hazard |
| `value_has_shell_hazard` ≈L43–51 | ★ Detectar espacio/tab en `inner` si `quoted==false` |
| `scan_dotenv_file` / `Violation.kind` | Reutilizar `dotenv-unquoted-metachar` **o** kind `dotenv-unquoted-whitespace` (preferir reutilizar kind existente salvo que Argos pida discriminación) |
| `collect_env_examples` / `--include-local-vault` | Alcance de ficheros **inalterado** |
| `line_has_source_dotenv` / scan shell | **Inalterado** (ya prohíbe `source`/`.` sobre `.env`) |
| tests modulares ≈L238+ | ★ Vacunas espacio / tab / quoted-with-space |

## Causa raíz

1. **Lista incompleta de hazards:** `SHELL_META` modela metacaracteres de control/redirección/expansión, pero omite whitespace, que en shell no citado provoca word-splitting y es el caso documentado en AUT-120.
2. **Desalineación doc↔gate:** `.env.example` ya exige entrecomillar espacios; el oráculo estático no lo verifica.
3. **No es un fallo de “falta source”:** el diseño correcto sigue siendo escaneo estático; **prohibido** remediar ejecutando `source` / shell sobre los ficheros.

## Solución (parche local; sin blueprint)

### L1 — Hazard whitespace en valores no citados

En `value_has_shell_hazard` (y/o `SHELL_META`):

1. Tras `strip_quotes`, si `quoted == true` → seguir devolviendo `false` (espacios/tabs **dentro** de comillas OK).
2. Si `quoted == false` y `inner` contiene `' '` **o** `\t` → `true`.
3. Conservar detección existente (`$()` + chars actuales de `SHELL_META`).
4. No tratar como hazard: valor vacío; valor sin whitespace ni metachar; comentarios (`#`); líneas no-`KEY=VALUE`.
5. Hint: mantener o afinar el texto hacia «Entrecomillar el valor ("...")…; cargar con `_sddia_load_vault`, no `source`» — debe mencionar whitespace si el hint actual no lo deja implícito.

### L2 — Alcance de ficheros (sin ampliar salvo necesidad)

1. Seguir escaneando `.dev/.env.example` (+ starter-kit example) por defecto.
2. Con `--include-local-vault`: `.dev/.env` y `.SddIA/.dev/.env` si existen.
3. **No** exigir escanear secretos versionados nuevos; la semilla habla de endurecer la **detección** en el parse, no de cambiar la política de qué paths se abren.
4. **Prohibido** invocar `source`, `bash -c`, o cualquier ejecución del contenido dotenv.

### L3 — Vacunas unitarias

| ID | Oráculo |
|----|---------|
| O-1 | `BAD=hello world` en `.dev/.env.example` → ≥1 violación; key `BAD` |
| O-2 | `TAB=hello\tworld` (tab literal) → violación |
| O-3 | `OK="hello world"` y `OK2='a b'` → `ok` / sin violación por esas keys |
| O-4 | Regresión: `TOKEN=abc\|def` sigue violando; `TOKEN="abc\|def"` sigue OK |
| O-5 | `cargo test -p sddia-qa` (filtro `gate_env_dotenv` / `aut287` / tests del módulo) verde |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | Valor dotenv **sin comillas** con espacio o tab → violación reportada (path/line/key). |
| AC-2 | Mismo valor **entrecomillado** (`"..."` o `'...'`) → no violación por whitespace. |
| AC-3 | Detección 100% estática: cero `source`/ejecución shell del contenido `.env*`. |
| AC-4 | No-regresión de hazards previos (`\| & ; $ \`` / `$()`). |
| AC-5 | Tests O-1…O-5 verdes; CLI `gate-env-dotenv-shell-hazard --json` coherente con el oráculo unitario. |
| AC-6 | Sin `plan.md` / sin proceso nuevo / sin semillas en `docs/todos/` desde Tekton/Argos. |

## Touchpoints

| Superficie | Cambio |
|------------|--------|
| `SddIA/tools/sddia-qa/src/gate_env_dotenv_shell_hazard.rs` | L1 hazard whitespace; L3 tests; hint si aplica |
| `main.rs` / CLI wiring | **No** requerido (comando ya registrado) |
| `.dev/.env.example` | Solo si el tipado post-fix tumba el repo con falsos positivos reales; preferir entrecomillar valores productivos existentes antes de debilitar el gate |

## Fuera de alcance

- Ejecutar o simular `source`/`.` sobre bóvedas para “validar”.
- Ampliar el conjunto de paths escaneados más allá de la política actual (salvo bug descubierto de no-cobertura de examples).
- Remediación masiva de bóvedas locales no versionadas (`.dev/.env` real) salvo que `--include-local-vault` se use en CI lab y falle — entonces entrecomillar, no relajar el gate.
- Cambiar `_sddia_load_vault` / loader de bóveda.
- Blueprint de proceso / KM `docs/todos/` (solo Cúmulo / `Kaizen_Alert_Required`).

## Blueprint

No aplica (fix localizado en un módulo de `sddia-qa`). Cascada: Tekton → `implementation.md` / `execution.md`; Argos → `validacion.md`. **No** se materializa `plan.md`.

## Riesgos / no-regresión

| Riesgo | Mitigación |
|--------|------------|
| Falso positivo en `.env.example` con valores documentados sin comillas | Tipar el example tras el parche; entrecomillar o comentar; no bajar el gate |
| Solo detectar espacio ASCII y olvidar tab | AC-1 / O-2 exigen ambos |
| Tratar whitespace **dentro** de comillas como hazard | `strip_quotes` + early-return `quoted` (O-3) |
| “Arreglar” con subprocess shell | Prohibido explícitamente (AC-3) |

## Veredicto de diseño

**design-ready** — contrato quirúrgico suficiente; `plan.md` no requerido.
