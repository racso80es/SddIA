---
feature_name: aut-184-forge-pbi-preflight-dryrun
created: "2026-12-06"
purpose: Estabilización de requisitos — preflight determinista y dry_run en forge-pbi (AUT-184)
process: feature
branch_name: feat/aut-184-forge-pbi-preflight-dryrun
persist_ref: docs/features/aut-184-forge-pbi-preflight-dryrun
document_id: PBI-CORE-FORGE-PBI-PREFLIGHT-DRYRUN
tracker_ref: AUT-184
related:
  - AUT-180
  - AUT-182
  - AUT-183
execution_id: "ba6fa5b0-ab5a-46ff-8151-d01d9f613d6a"
phase: mayeuta-stabilization
agents: mayeuta
---

# Clarificación — aut-184-forge-pbi-preflight-dryrun

Semilla `PBI-CORE-FORGE-PBI-PREFLIGHT-DRYRUN` (type: `kaizen`, value_class: `BLINDAJE`). Este artefacto fija laudos de requisitos; no es blueprint de implementación.

## D0 — Problema

Los controles mecánicos previos al alta de PBIs (DoR por `type`, YAML sin claves duplicadas, gate DA-2, catálogo `effort_est`/`value_class`, recuentos efímeros de cápsulas en Criterios de Aceptación) viven hoy en prompts de Tormentosa/Mayeuta. Eso consume contexto en cada forja y deja rebotes tardíos al entrar en `refine-item`.

Estado verificado del código (2026-12-06):

- `refine_item/mod.rs` declara `mod dor;` **privado** (L3); no reexporta `dor`.
- `dor::required_sections` para `kaizen` exige `Fricción`, `Propuesta`, `Métrica de mejora` (L158); `dor_gaps`/`dor_ok` en L222–L232.
- `forge_pbi::run` (L662) destila título, calcula `forge_key`, llama `find_prior_forge` (definición L432; llamada L695) y, si no hay prior, `tracker_registration_phase` (L554) → `create_issue`. **No** hay preflight DoR/YAML/DA-2/catálogo ni parámetro `dry_run`.
- Contrato `forge-pbi.md` v1.0.2: inputs actuales `raw_idea`, `project_slug`, `process`, `historia_ref`, `tipo` — **sin** `dry_run`.

## D1 — Laudos

| Ref | Pregunta | Laudo |
|-----|----------|-------|
| **L-REUSE** | ¿Cómo se reutiliza DoR? | Exponer `pub(crate) mod dor` desde `refine_item/mod.rs` (o extraer a módulo compartido bajo `handlers/` si la compilación lo exige). `forge_pbi` invoca `dor::required_sections` / `dor::dor_gaps` / `dor::dor_ok` sobre el cuerpo markdown candidato **antes** de `tracker_registration_phase`. No mutar la semántica DoR de `refine-item` más allá de la visibilidad. |
| **L-TYPE** | ¿Qué `type` alimenta DoR en forja? | Resolver tipo con la misma canónica que DoR: preferir `tipo` del input (`kaizen`\|`deuda`\|`spike`) y, si el cuerpo trae frontmatter `type`, ese valor; `process: bug-fix` → perfil `fix`. Canónica vía `dor::canonicalize_item_type` / `resolve_item_type` según datos disponibles en el borrador. |
| **L-BODY** | ¿Sobre qué texto corre el preflight? | Sobre el markdown compuesto que iría a `create_issue` (`compose_item_markdown` / borrador previo al registro): frontmatter + secciones del `raw_idea`. El preflight **no** exige reescritura LLM; rechaza huecos DoR (`dor_gaps` no vacío). |
| **L-YAML** | ¿Cómo se tratan claves duplicadas? | Parseo estricto del frontmatter YAML del borrador: **rechazo** (error) si hay claves repetidas en el mismo mapeo, **antes** de serializar/registrar. No silenciar colisiones del parser permisivo. |
| **L-DA2** | ¿Qué viola DA-2 en forja? | **Error** si el borrador (frontmatter o cuerpo) coincide con `(?<!\.)SddIA/(telemetry\|workspaces\|radamanto\|proofs)` (rutas de instancia sin prefijo `.SddIA/`). Rutas canónicas de código `SddIA/engine/...` u otras fuera de ese patrón **no** disparan este gate. |
| **L-CAT** | ¿Catálogo Fase 1? | Si `effort_est` aparece → debe ser exactamente `S`\|`M`\|`L`. Si `value_class` aparece → `CAPACIDAD`\|`FRICCION`\|`BLINDAJE`\|`HIGIENE`. Ausencia de la clave = no exigirla en esta fase (no inventar campos obligatorios nuevos). Valor fuera de catálogo = **error**. |
| **L-EPH** | ¿Recuentos efímeros en CA? | En la sección **Criterios de Aceptación** (o equivalente canónico del tipo), detectar recuentos fijos tipo `N/N` acoplados a cápsulas/binarios (p. ej. menciones a cápsula/crate/binary junto a fracción numérica). **Severidad: error (bloquea alta)**. Formas aceptadas: invariantes simbólicos (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`). Tests con **fixtures sintéticos** independientes del recuento real del repo. |
| **L-ORDER** | ¿Orden del preflight? | Tras validación mínima de inputs (`raw_idea`, `project_slug`, título) y contraste anti-duplicados (`find_prior_forge` + refs): ejecutar preflight completo; **solo entonces** —si `dry_run=false` y no hay prior reutilizable— invocar `tracker_registration_phase`/`create_issue`. |
| **L-DRY** | ¿Qué es `dry_run`? | Input opcional `dry_run: bool` (default `false`) en contrato `forge-pbi.md` y en `forge_pbi::run`. Con `true`: mismas validaciones de entrada + anti-duplicados + preflight; respuesta = DTO diagnóstico estructurado; **0** llamadas a `create_issue`; **0** escrituras ledger; **0** emisiones `PBI_Forged`/eventos de alta. Con `false`/ausente: flujo actual de alta preservado tras preflight OK. |
| **L-DTO** | ¿Forma del diagnóstico? | Campos canónicos: `ok: bool`, `errors: [...]`, `warnings: [...]`, `duplicate_matches: [...]`. `ok=false` si hay al menos un error de preflight o de validación de entrada. Los matches de prior/idempotencia van en `duplicate_matches` (informativos; no sustituyen el short-circuit de reuso en modo escritura). |
| **L-WARN** | ¿Cuándo hay warnings? | Reservados a señales no bloqueantes del preflight (p. ej. heurísticas débiles que no cumplan el patrón duro de L-EPH). DoR, YAML duplicado, DA-2 y catálogo cerrado son **siempre error**. |
| **L-TESTS** | ¿Oráculo? | Vacunas unitarias Rust bajo `--lib`, ejecutables vía `sddia-qa run-cargo-test` (**sin** `--test` ni bash crudo en MCP), cubriendo AC-1..AC-3. Verificación de paridad `KA-TOR-01` (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`) en el ciclo de validación posterior. |
| **L-SCOPE** | ¿Fuera? | Honestidad semántica de talla / puntos ciegos de negocio (Tormentosa/Mayeuta). Cambios de comportamiento de `refine-item` salvo exposición de `dor`. Renderizador Linear. Nuevos eventos EDA. |

## D2 — Criterios observables

| ID | Criterio |
|----|----------|
| AC-1 | Antes de `create_issue`, rechazo determinista si: DoR incompleto, YAML con claves duplicadas, violación DA-2, o `effort_est`/`value_class` fuera de catálogo. |
| AC-2 | Recuentos fijos efímeros de cápsulas/binarios en Criterios de Aceptación → bloqueo; fixtures sintéticos (no acoplados al árbol vivo). |
| AC-3 | `dry_run: true` → preflight + anti-duplicados + DTO (`ok`, `errors`, `warnings`, `duplicate_matches`) y `create_issue_invoked == false` / 0 altas. `dry_run: false`\|ausente → flujo normal tras preflight OK. |
| AC-4 | Tests `--lib` vía `sddia-qa run-cargo-test` cubren AC-1..AC-3; `KA-TOR-01` en verde con invariantes simbólicos citados. |

## D3 — Fuera de alcance

- Validación semántica de honestidad de talla o detección de puntos ciegos de negocio.
- Cambios en `refine-item` salvo exponer `dor` como módulo reutilizable.
- Cambios en el renderizador de Linear.
- Creación de nuevos eventos EDA.

## D4 — Dependencias

- **AUT-180**, **AUT-182**, **AUT-183** — related (contexto de blindaje/intake Kaizen); no bloquean la estabilización de este preflight.
- Evidencia locked: `forge_pbi.rs` (`run` L662, `tracker_registration_phase` L554, `find_prior_forge` L432/llamada L695, `distill_title_from_raw_idea` L147, `tipo_label_key` L52, `build_pbi_labels` L173, `forge_identity_key` L208), `refine_item/dor.rs`, `refine_item/mod.rs` L3, `item_lifecycle_frontmatter.rs`, `tracker_item_document.rs`, `engine/mod.rs` despacho L247–L248, `forge-pbi.md` v1.0.2.

## D5 — Evidencia verificada (Estabilización)

| Hecho | Evidencia |
|-------|-----------|
| `dor` privado a `refine_item` | `refine_item/mod.rs` L3 `mod dor;` |
| Secciones `kaizen` | `dor.rs` `required_sections` L144–L168 (`kaizen` L158) |
| `dor_gaps` / `dor_ok` | `dor.rs` L222 / L232 |
| Alta sin preflight mecánico | `forge_pbi::run` L662→L743 llama registro sin DoR/YAML/DA-2 |
| Anti-duplicados existentes | `find_prior_forge` L432; llamada en `run` L695 |
| Contrato sin `dry_run` | `forge-pbi.md` v1.0.2 `inputs` |
| Compose / dialecto tracker | `tracker_item_document.rs` (`compose_item_markdown`, `dialect_for_tracker_provider`) |
| Frontmatter de forja | `item_lifecycle_frontmatter.rs` `forge_frontmatter_lines` |
