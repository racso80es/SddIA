---
feature_name: sw-cycle-persist-rbac-granular
created: "2026-12-22"
updated: "2026-12-22"
process: feature
branch_name: feat/sw-cycle-persist-rbac-granular
persist_ref: docs/features/sw-cycle-persist-rbac-granular
pbi_ref: AUT-328
tracker_ref: AUT-328
execution_id: "5634b3b3-c628-4dc4-a61f-c78f49130752"
refinement_execution_id: "50a4e524-97e9-4814-9fd4-4dcacc373832"
norm_ref: features-documentation-pattern
architecture_ref: SDDIA-ARTIFACTS-ARCH-PRINCIPLES v1.3.0 (§6.4 Opción R2)
epic: FORJA-PERSISTENCIA-V2-BLOQUE1
status: requisitos-estabilizados
mayeuta_verdict: ok
laudo: sw-cycle-persist-rbac-granular-r2
phase: Estabilización de Requisitos
agents: mayeuta
depends_on:
  - AUT-324
  - AUT-327
---

# Objetivos — sw-cycle-persist-rbac-granular

## Misión

Implementar la **Opción R2** (Persistencia de Artefactos v2, **AUT-328**): RBAC granular por operación de `sw-cycle-persist` en Cerbero DI y entrada controlada en `sddia-workspace-server`, manteniendo un único binario ELF y apoyándose en **AUT-324** y **AUT-327**.

**Por qué:** AUT-324 alineó el contexto de la tool a `filesystem-ops` y el ELF canónico. AUT-327 expuso ops v2 de distinta sensibilidad (`read`, `write`, `patch_state`, `validate` frente a `seal`). Cerbero DI sigue autorizando el proveedor completo por intersección de `context`. El proceso `feature` declara `filesystem-ops`, de modo que conceder ese contexto otorgaría sellado implícito. El workspace-server solo admite `fs_*` / `git_*` / `run_check` y deniega `--tool`; no hay aduana para invocar el ELF único bajo política Cerbero.

## Punto objetivo

> **O-AUT-328:** Cerbero autoriza `sw-cycle-persist` por operación; `read`/`write`/`patch_state`/`validate` pasan con permiso ordinario; `seal` exige política explícita de sellado; `filesystem-ops` solo no sella; `sddia-workspace-server` invoca el ELF único bajo Cerbero, deniega `seal` por defecto y conserva `CERBERO_DENY` para `--tool` y herramientas arbitrarias; cápsulas cierran sin conteo mágico de binarios.

## Alcance

| Dentro | Fuera |
|--------|-------|
| Autorización granular (`tool:sw-cycle-persist#<op>` o `allowed_ops`) resuelta desde las políticas del solicitante | Bifurcar el ELF de `sw-cycle-persist` |
| Segregar ops ordinarias (`read`, `write`, `patch_state`, `validate`) de `seal` | Tratar `filesystem-ops` como permiso implícito de `seal` |
| Conservar `action:crypto-broker` y el allow por `context` del resto de proveedores | Abrir `--tool` genérico vía `run_check` |
| Fallo cerrado DI (`CerberoDiCode::RbacDenied` / `CERBERO_RBAC_DENIED`) + dead-letter | Reabrir AUT-324 (contexto/ELF) o AUT-327 (DTOs/ops v2) |
| Entrada controlada MCP al ELF único vía `resolve_native_capsule` / `invoke_skill` | Persistir `SDDIA-ARTIFACTS-ARCH-PRINCIPLES` bajo `docs/` |
| Perfil del servidor: ops ordinarias allow; `seal` deny salvo autorización explícita | Ampliar la matriz `execution-contexts.md` |
| Conservar `SERVER_CONTEXTS` / `fs_*` / `git_*` / `run_check` y `CERBERO_DENY` de `--tool` (L115-117) | Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos |
| Forma de política y nombre de superficie MCP: los cierra Dedalo | Pares `.json` en este expediente de estabilización |

## Objetivos medibles

| ID | Objetivo | Criterio |
|----|----------|----------|
| **O1** | Allow de ops ordinarias con permiso ordinario | AC-1 |
| **O2** | `seal` denegado sin permiso y permitido con política explícita | AC-2 |
| **O3** | Fail-closed DI + dead-letter; crypto-broker y context-allow conservados | AC-3 |
| **O4** | Entrada MCP controlada; `seal` y `--tool` denegados fail-closed | AC-4 |
| **O5** | ELF único; reutilizar cápsulas nativas; aduana `fs_*`/`git_*`/`run_check` intacta | AC-5 |
| **O6** | Suite `execute-process` + `sddia-workspace-server` en verde | AC-6 |
| **O7** | Cápsulas saneadas | AC-7 |

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| **AC-1** | Tests unitarios en `cerbero_di_rbac.rs` verifican allow para `read`/`write`/`patch_state`/`validate` con permiso ordinario. |
| **AC-2** | Tests unitarios en `cerbero_di_rbac.rs` verifican `CERBERO_RBAC_DENIED` al invocar `seal` sin permiso de sellado, y allow de `seal` con política explícita (`tool:sw-cycle-persist#seal` o `allowed_ops` equivalente). |
| **AC-3** | Intento no autorizado en DI mantiene fallo cerrado `CerberoDiCode::RbacDenied` y emisión a dead-letter. La regla `action:crypto-broker` y el allow por `context` del resto de proveedores permanecen. |
| **AC-4** | Tests unitarios en `sddia-workspace-server` verifican la entrada controlada al ELF único `sw-cycle-persist`, el allow de operaciones ordinarias del perfil del servidor, y el rechazo fail-closed de `seal` (salvo autorización explícita) y de `--tool` no autorizados (`CERBERO_DENY`, L115-117). |
| **AC-5** | La entrada MCP reutiliza `resolve_native_capsule` e `invoke_skill`; `fs_*` / `git_*` / `run_check` siguen gobernados; no se bifurca el ELF. |
| **AC-6** | `cargo test -p execute-process -p sddia-workspace-server` en verde. |
| **AC-7** | `sddia-qa verify-compiled-capsules --json` con `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`, con un único binario ELF canónico para `sw-cycle-persist`. |

## Contexto estabilizado

| Hecho | Impacto |
|-------|---------|
| Tracker | **AUT-328** (Linear; canal `.SddIA/state/tracker-outbound/AUT-328.jsonl`) |
| Semilla | Kaizen refinada (`refine-item` `50a4e524-…`, verdict `refined`, `open_questions: []`) |
| Dependencias | **AUT-324** APTO (`docs/fixes/aut-324`); **AUT-327** APTO (`docs/features/sw-cycle-persist-v2`) |
| Hueco vivo | Cerbero DI autoriza el proveedor completo; workspace-server no expone `sw-cycle-persist`; `filesystem-ops` + `feature` cruzaría `seal` si se abriera el proveedor sin granularidad |
| Baseline de semilla | `39bf78cb` |
| Clarificaciones | `clarify.md` (laudos L-*; veredicto **ok**) |
| Continuidad | Dedalo: `spec.md` / `plan.md` |
| `execution_id` | `5634b3b3-c628-4dc4-a61f-c78f49130752` |
| `persist_ref` tipado | `docs/features/sw-cycle-persist-rbac-granular` (`PersistKind::Feature`) |

## No objetivos

- Bifurcar el ELF o crear un binario de sellado separado.
- Abrir `--tool` vía `run_check`.
- Reabrir primitivas Core, DTOs v2 o el alineamiento de contexto/ELF de AUT-324.
- Clasificar `reseal_validacion` como operación ordinaria R2.
- Aplicar ya pares `.json` en este expediente de estabilización: `clarify.md` y `objectives.md` siguen el patrón `.md` vigente de este directorio v1.
- Persistir la spec constitucional bajo `docs/`.
- Semillas Kaizen en `docs/todos/` desde Mayeuta/Tekton/Argos.

## Dependencias

- **AUT-324** — cerrada APTO; `context: filesystem-ops`; ELF canónico `sw-cycle-persist`.
- **AUT-327** — cerrada APTO; ops v2 `read` / `write` / `patch_state` / `seal` / `validate`.
- Contexto ya en `main`: MAN-60 / crate y cápsula `sw-cycle-persist`.
- SSOT: `process/feature.md`, `features-documentation-pattern.md` 1.3.0, `execution-contexts.md`, `cerbero_di_rbac.rs`, workspace-server Cerbero/cápsulas.
- Norma `features-documentation-pattern`.
- Clarificaciones canónicas: `clarify.md`.

## Ley aplicada

- Norma `features-documentation-pattern` (un `.md` por fase + frontmatter)
- Proceso `feature`; Git exclusivamente vía `skill:git-manager`
- Jerarquía: Acción → Agente → Skill → Tools
- Tracker Linear: cierre documental sin fichero nuevo en `docs/todos/`
- Clarificaciones canónicas: `clarify.md`
- Materialización del piloto solo vía MCP `sddia-workspace-server`
