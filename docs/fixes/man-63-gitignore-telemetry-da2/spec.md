---
feature_name: man-63-gitignore-telemetry-da2
created: "2026-12-04"
process: bug-fix
branch_name: fix/man-63-gitignore-telemetry-da2
persist_ref: docs/fixes/man-63-gitignore-telemetry-da2
document_id: PBI-955b0f06
tracker_ref: MAN-63
project_slug: core
execution_id: "8dc8c407-d4db-4687-a68d-a9562b71b38b"
refinement_execution_id: "68932c50-da1e-4dda-a4cf-7f2bfc3c8fe2"
refined_by: mayeuta
delivery_mode: branch_pr
base: main
agent: dedalo
phase: diseno-fix
status: design-ready
---

# Spec — MAN-63: `.SddIA/telemetry/` en `.gitignore` (DA-2)

Entrada: `objectives.md` + semilla refinada `PBI-955b0f06` / tracker **MAN-63**.
Fix quirúrgico de higiene Git. **No** se emite `plan.md`: sin blueprint genómico ni mutación de proceso; este `spec.md` es contrato suficiente para Tekton.

## Problema

Tras introducir el directorio efímero `.SddIA/telemetry/` (`AUT-163`, `AUT-164`, `AUT-165`), los ficheros bajo `.SddIA/telemetry/executions/` aparecen como **untracked** y provocan falsos bloqueos `dirty-worktree` en:

- `workspace_init`
- Gate pre-PR QA de `delivery-close-cycle`

aunque el aislamiento de instancia (**DA-2**) exige que esa telemetría **no** entre en el control de versiones.

Fricción recurrente documentada:

| Exec | Contexto |
|------|----------|
| `8d11426f` / `bd3d6614` | `AUT-164` |
| `b255e9cf` | `AUT-165` |

Workaround actual: `SDDIA_LAB_ALLOW_DIRTY=1` (bypass de laboratorio; no es solución).

## Reproducción (locked)

1. Clon limpio **sin** regla local en `.git/info/exclude`.
2. Dejar (o generar) ficheros bajo `.SddIA/telemetry/executions/`.
3. `git status --porcelain` → rutas untracked bajo `.SddIA/telemetry/`.
4. `workspace_init` o Gate pre-PR QA de `delivery-close-cycle` → `dirty-worktree` salvo bypass.
5. `git check-ignore -v .SddIA/telemetry/` **no** resuelve contra el `.gitignore` de raíz.

## Causa raíz

El `.gitignore` versionado en raíz ya cubre directorios efímeros de instancia en el bloque «Workspaces operativos impermanentes», entre ellos:

- `.SddIA/workspaces/`
- `.SddIA/radamanto/`
- `.SddIA/sandbox/`
- `.SddIA/telemetry-compliance/`

pero **no** incluye `.SddIA/telemetry/` (ni `.SddIA/telemetry/executions/`). La telemetría estructurada introducida por `AUT-163`/`AUT-164`/`AUT-165` quedó fuera del genoma de exclusión → untracked → dirty falso.

## Solución

Añadir **una** entrada versionada al `.gitignore` de raíz, en el mismo bloque de directorios efímeros de instancia:

```gitignore
.SddIA/telemetry/
```

Colocación canónica: inmediatamente junto a `.SddIA/telemetry-compliance/` (o al final del bloque «Workspaces operativos impermanentes»), con comentario breve que ancle DA-2 / telemetría de instancia (`AUT-163+`).

### Validación obligatoria (Tekton / Argos)

Sin entradas locales en `.git/info/exclude` que enmascaren el resultado:

1. `git check-ignore -v .SddIA/telemetry/` → resuelve contra `.gitignore` de raíz (AC-1).
2. Con ficheros presentes en `.SddIA/telemetry/executions/`, `git status --porcelain` → `0` líneas por telemetría (AC-2).
3. Diff de entrega vs `origin/main`: solo `.gitignore` + artefactos del proceso bajo `docs/fixes/man-63-gitignore-telemetry-da2/`; **0** paths bajo `.SddIA/` versionados (AC-3).
4. **AC-4 (dos capas):** en `verification`, oráculos de higiene anteriores (exclude vacío, `check-ignore` → `.gitignore`, porcelain limpio por telemetría); en `delivery_close`, `workspace_init`/`delivery-close-cycle` sin `SDDIA_LAB_ALLOW_DIRTY=1` (corrida `8dc8c407` + cierre de entrega).

Git exclusivamente vía `skill:git-manager` (cápsula nativa / handler PPR); sin bypass raw destructivo.

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Sin entradas locales en `.git/info/exclude`, `git check-ignore -v .SddIA/telemetry/` resuelve contra `.gitignore` en raíz. |
| **AC-2** | Existiendo ficheros en `.SddIA/telemetry/executions/`, `git status --porcelain` no lista rutas de telemetría (`0` untracked por telemetría). |
| **AC-3** | `git diff --name-only origin/main...HEAD` contiene exclusivamente `.gitignore` (+ artefactos `bug-fix` en `docs/fixes/`) y `0` ficheros bajo `.SddIA/`. |
| **AC-4** | **En fase `verification` (Argos, antes de `delivery_close`):** sin regla local en `.git/info/exclude` para telemetría; `git check-ignore -v .SddIA/telemetry/` resuelve a `.gitignore` de raíz; **0** líneas bajo `.SddIA/telemetry/` en `git status --porcelain` con ficheros presentes en `executions/`. **Ejecución efectiva sin bypass:** `workspace_init` de la corrida `execution_id` `8dc8c407-d4db-4687-a68d-a9562b71b38b` (resume, sin `SDDIA_LAB_ALLOW_DIRTY=1`) y la fase `delivery_close` / Gate pre-PR QA de `delivery-close-cycle` inmediatamente posterior, también sin `SDDIA_LAB_ALLOW_DIRTY=1`. |

## Fuera de alcance

- Modificar esquema, ubicación o escritura de `.SddIA/telemetry/` (`AUT-163` / `AUT-164` / `AUT-165`).
- Retención / rotación / poda en `.SddIA/telemetry/executions/`.
- Alterar la lógica de detección `dirty-worktree` en `workspace_init` o `delivery-close-cycle`.
- Recompilar binarios o código Rust/Shell (`KA-TOR-01` sin impacto).
- Blueprint de proceso nuevo o mutación de genoma bajo `SddIA/process/`.
- Semillas Kaizen en `docs/todos/` (solo `agent:cumulo` / evento `Kaizen_Alert_Required`).
- Reescribir `{persist}/_agent_handoff.md` entero.

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `.gitignore` | Añadir `.SddIA/telemetry/` al bloque de directorios efímeros de instancia (junto a `.SddIA/telemetry-compliance/`). |
| `docs/fixes/man-63-gitignore-telemetry-da2/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores. |

## Remisiones

| Ítem | Destino |
|------|---------|
| Semilla | `PBI-955b0f06` / tracker **MAN-63** |
| Telemetría instancia | `AUT-163`, `AUT-164`, `AUT-165` |
| Aislamiento instancia | **DA-2** |
| Tormenta / impacto binario | `KA-TOR-01` (sin cambio de código) |
| Evidencia exec | `8d11426f`, `bd3d6614`, `b255e9cf` |

## Nota blueprint

No se emite `plan.md`: cambio de una línea en `.gitignore`; contrato completo en este `spec.md`.
