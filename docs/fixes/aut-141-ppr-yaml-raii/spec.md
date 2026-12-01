---
feature_name: aut-141-ppr-yaml-raii
created: "2026-12-01"
process: bug-fix
phase: design
branch_name: fix/aut-141-ppr-yaml-raii
persist_ref: docs/fixes/aut-141-ppr-yaml-raii
pbi_ref: AUT-141
document_id: PBI-909e0ee1
uuid: 08a66334-d86e-4550-a207-6ab68f42f846
tracker_ref: AUT-141
historia_ref: AUT-131
execution_id: "82333982-3627-4939-9298-b96b574266cd"
depends_on:
  - MAN-57
---
# Spec — AUT-141 PPR YAML RAII (juicio vs serialización)

## Misión

Eliminar el falso rechazo `apto_coherence_execution_blocked` / `validacion_unreadable` en `pull-request-review` y los colaterales de cierre: worktree sucio en aborto y `execution_report.status_code` mentiroso. El juicio semántico de Argos viaja en JSON tipado; la materialización de `validacion.md` es determinista (Imprenta / `serde_yaml`); el cierre restaura `persist_ref` y estado local PPR también en rutas de error (RAII).

## Diagnóstico (causa raíz)

1. **Serialización LLM.** En F5 Argos escribe `validacion.md` con escalares planos que contienen `: ` (p. ej. `formal_evidence_detail=…verify-process-integrity: OK`). `serde_yaml` aborta; el handoff sí escapa el mismo campo (`_yaml_escape` en `kalma2-agent-runtime-cursor.py`), pero la garantía no llega a `validacion.md`.
2. **Gate post-runner.** `validate_apto_coherence` → `load_frontmatter_yaml` falla tras fases `executed` → `friction_id: apto_coherence_execution_blocked`.
3. **Restore solo en éxito.** `residual_runner` condiciona `restore_persist_ref_worktree` a `verdict.success` (tras el gate). En aborto quedan sucios `validacion.md`, `_agent_handoff.md` y residuales fuera de `persist_ref`.
4. **Reporte prematuro.** `try_persist_execution_report` corre con `status_code` previo al gate → `execution_report.json` con `0` frente a `exitCode: 1`.

Testigos: AUT-137 (`9d67aa6f`, `2952c84b`); AUT-139 (`9fb4ee7e`, `e867d69e`). No alterar sus ramas/worktrees.

## Directriz arquitectónica (D1–D5, Mayeuta 2026-11-30)

| ID | Decisión |
|----|----------|
| D1 | Separación juicio vs serialización: Argos emite `ReviewVerdictDto`; **prohibido** resolver solo endureciendo el prompt de comillas. |
| D2 | Consumir Imprenta/contratos de **MAN-57** (`sddia-io` / `sddia-artifacts` + `serde_yaml`); no reimplementar la capa. |
| D3 | Cierre incondicional (RAII): restore de `persist_ref` + limpieza de mutaciones PPR fuera de `persist_ref` también en aborto. |
| D4 | Persistir `execution_report` **después** del veredicto/gate final. |
| D5 | Regresión obligatoria (YAML especial + restore en aborto + `status_code`). |

**Fuera de alcance:** AUT-127; reimplementar MAN-57; escritura manual de frontmatter YAML por el LLM; ramas AUT-137/139.

## AC

| ID | Criterio | Oráculo |
|----|----------|---------|
| AC-1 | Dictamen tipado JSON con `formal_evidence_detail` conteniendo `: ` (y `#`, `---`, comillas, saltos) → `validacion.md` re-parseable por `load_frontmatter_yaml` sin `validacion_unreadable`. Fallo de contrato se detecta en fase (F5/post-F5), no solo tras el runner. | Fixture round-trip + test Imprenta; F5 bloquea si DTO inválido |
| AC-2 | Ante `verdict.success == false` / bloqueo F7 o gate post-runner, se ejecuta `restore_persist_ref_worktree` y se reporta en el sobre (`persist_worktree_restore` / `persist_worktree_restore_error`). | Test aborto coherencia → restore en sobre |
| AC-3 | Tras PPR (éxito o aborto), `.SddIA/state/dlq-kaizen-alerts.json` y artefactos transitorios afines de la corrida **no** quedan sucios: limpieza/restauración explícita (no mera exclusión documental). | Porcelain limpio en ruta allowlist post-cierre |
| AC-4 | `execution_report.status_code` alineado al `exitCode` del sobre tras gate/veredicto final (incluido rechazo por coherencia). | `status_code == exitCode` en fixture aborto |
| AC-5 | Suite regresión: (a) escalar `a: b: c` sin comillas en DTO → YAML serializado determinista y parse OK; (b) aborto F7/gate → `persist_ref` limpio; (c) `execution_report.status_code != 0` alineado. | `cargo test -p execute-process --lib` (+ test Imprenta si aplica) |

## Superficies

| Área | Cambio |
|------|--------|
| `SddIA/contracts/` + `sddia-io` | Schema/DTO `sddia.agent.review-verdict/1.0` (`ReviewVerdictDto`); paridad JsonSchema ↔ fichero. |
| Imprenta (`sddia-io::imprenta` / opcional `tool:sddia-artifacts`) | Materializar `validacion.md` desde DTO → `ImprentaArtifactV1` (`template_id` documental autorizado). |
| `kalma2-agent-runtime-cursor.py` `role_brief` Argos | Instruir emisión de `ReviewVerdictDto` JSON (p. ej. `verdict.json` en workspace); **no** frontmatter YAML libre. |
| `agents/argos.md` / genoma PPR | Nota normativa: juez emite JSON tipado; serialización fuera del LLM. |
| `pull_request_review.rs` | Hook post-F5: validar DTO → Imprenta → escribir `persist_ref/validacion.md`; ampliar restore allowlist estado local. |
| `residual_runner.rs` | (1) Restore RAII **independiente** de `verdict.success`; (2) mover `try_persist_execution_report` **después** de gates que mutan `status_code`. |
| `apto_coherence.rs` / `parser.rs` | Sin cambio de semántica de contraste; se benefician de YAML siempre parseable. Tests de fixture ilegible → normalizado vía Imprenta o fallo temprano de fase. |
| `dlq_kaizen_alert.rs` / cierre PPR | Restaurar `.SddIA/state/dlq-kaizen-alerts.json` (tracked) al cierre incondicional si PPR lo ensució. |

## Diseño estabilizado

### 1. Juicio tipado → Imprenta (AC-1 / D1–D2)

```text
Argos (LLM) → ReviewVerdictDto JSON
                 ↓ validate (schema)
              map → ImprentaArtifactV1
                 ↓ materialize_artifact_markdown / sddia-artifacts
              persist_ref/validacion.md  (serde_yaml escapa : # ---)
                 ↓ load_frontmatter_yaml OK
              validate_apto_coherence / F7
```

Campos mínimos del DTO (contrato `sddia.agent.review-verdict` SemVer `1.0.0`):

- `schema` / `version`
- `global`: `APTO` \| `NO_APTO`
- `checks`: mapa string→string (gates)
- `git_changes`: lista opcional
- `branch`: string opcional
- `formal_evidence_detail`: string (puede contener `: `)
- `verdict`: `aprobado` \| `requiere_cambios` \| `rechazado` (o equivalente ya usado en PPR)
- `blocking_findings` / `non_blocking_findings`: listas
- `body_markdown`: cuerpo libre del informe

Reglas:

- El LLM **no** escribe el bloque `---` YAML de `validacion.md`.
- Si el DTO falta o no valida tras F5 → fase/bloqueo tipado con `friction_id` de contrato (fase identificada), no `validacion_unreadable` silencioso post-runner.
- Reutilizar `materialize_yaml_frontmatter` (ya demuestra round-trip con `: ` en `sddia-io`).

### 2. Cierre RAII (AC-2 / AC-3 / D3)

Orden de cierre PPR en `residual_runner` (esqueleto):

```text
1. Gates que pueden mutar verdict/status_code
   (apto_coherence, …)
2. finally / incondicional:
   a. restore_persist_ref_worktree(persist_ref)  // también si success==false
   b. restore_ppr_ephemeral_state()             // dlq-kaizen-alerts.json (+ allowlist)
   c. reportar persist_worktree_restore[_error] en el sobre
3. try_persist_execution_report(..., status_code_final, ...)
4. Ok(OrchestratorEnvelope { status_code, exit_code, ... })
```

Notas:

- `restore_persist_ref_worktree` (AUT-134) se **desacopla** de `verdict.success`; en éxito se mantiene el comportamiento actual (incl. borrado de `_agent_handoff.md` untracked).
- En aborto **no** promover `state.verdict=aprobado` ni emitir atestación de aprobación; solo restore + reporte.
- AC-3: `git restore --source=HEAD --worktree -- .SddIA/state/dlq-kaizen-alerts.json` (si tracked) en el mismo `finally`. Decisión Mayeuta: **restaurar**, no documentar exclusión.
- No ampliar restore a todo `.SddIA/`; allowlist explícita de mutaciones PPR.

### 3. Señal terminal honesta (AC-4 / D4)

Mover la única escritura de `execution_report.json` del cierre residual a **después** de mutaciones de `status_code` (coherencia + restore-error). El sobre y el fichero deben coincidir.

### 4. Regresión (AC-5 / D5)

- Unit: DTO con `formal_evidence_detail = "verify-process-integrity: OK"` → markdown → `parse_frontmatter_from_str` Ok.
- Unit/integración crate: simular fallo `validate_apto_coherence` → assert restore llamado / porcelain limpio bajo `persist_ref` + allowlist estado.
- Unit: tras gate que fuerza `status_code=1`, el JSON persistido tiene `status_code: 1`.

## Dependencia

- **MAN-57** (capa `SddIA/contracts` + Imprenta): consumir APIs ya materializadas (`ImprentaArtifactV1`, `materialize_*`). Si la rama de entrega de AUT-141 no incluye aún MAN-57 en `main`, bascular/mergear o cherry-pickear la capa antes de Tekton DTO+render; **no** reimplementar.
- Precedentes: AUT-134 (restore en éxito); testigos AUT-137 / AUT-139.

## Riesgos / no-regresión

- No bajar `global` ni alterar semántica de `validate_apto_coherence`.
- No restaurar `persist_ref` de PRs ajenos ni tocar worktrees AUT-137/139 desde este ítem.
- No emitir `qa-attestation` ni handoff `accept-pr` en caminos de aborto por coherencia.
- Brief Argos: cambio de **forma de salida** (JSON), no checklist de escape YAML.
- Paridad contratos: nuevo schema entra en `verify-contracts-parity` / catálogo `ola0` o extensión post-Ola0 documentada.
