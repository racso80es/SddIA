---
feature_name: aut-184-forge-pbi-preflight-dryrun
created: "2026-12-06"
process: feature
purpose: Blueprint mecanizable — preflight determinista (DoR/YAML/DA-2/catálogo/efímeros) + dry_run en forge-pbi
base: main
scope: forge_pbi preflight + pub(crate) dor + contrato forge-pbi.md dry_run + vacunas --lib
branch_name: feat/aut-184-forge-pbi-preflight-dryrun
persist_ref: docs/features/aut-184-forge-pbi-preflight-dryrun
tracker_ref: AUT-184
document_id: PBI-CORE-FORGE-PBI-PREFLIGHT-DRYRUN
related:
  - AUT-180
  - AUT-182
  - AUT-183
execution_id: "ba6fa5b0-ab5a-46ff-8151-d01d9f613d6a"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-184-forge-pbi-preflight-dryrun (`AUT-184`)

Laudos bloqueados: `L-REUSE`…`L-SCOPE` (`clarify.md`). Esta spec fija firmas, orden de gates, DTO y oráculos; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| `dor` privado a `refine_item` | `SddIA/engine/execute-process/src/engine/handlers/refine_item/mod.rs` L3 `mod dor;` |
| Secciones `kaizen` | `refine_item/dor.rs` `required_sections` L144–L168 (`kaizen` L158 → `Fricción`, `Propuesta`, `Métrica de mejora`) |
| API DoR | `dor_gaps` L222, `dor_ok` L232, `canonicalize_item_type` L239, `resolve_item_type` L249 |
| Alta sin preflight mecánico | `forge_pbi::run` L662→L743: tras `find_prior_forge` (L695) construye draft (L730) y llama `tracker_registration_phase` (L554) sin DoR/YAML/DA-2/catálogo |
| Anti-duplicados existentes | `find_prior_forge` L432; short-circuit `idempotent-reuse` L736–L741 |
| Compose / dialecto | `tracker_item_document.rs` `compose_item_markdown`, `dialect_for_tracker_provider` |
| Frontmatter de forja | `item_lifecycle_frontmatter.rs` `forge_frontmatter_lines` L28 |
| YAML permisivo (sin dup-detect) | `core/parser.rs` `serde_yaml::from_str` — colapsa claves duplicadas |
| Contrato sin `dry_run` | `SddIA/library/codexes/codex-software-engineering/process/forge-pbi.md` v1.0.2 |
| Despacho | `engine/mod.rs` → `handlers::forge_pbi::run` |
| `regex` crate **sin** lookbehind | Implementar DA-2 sin `(?<!\.)`; ver §3.3 |

## 1. Visibilidad DoR (`AC-1` / `L-REUSE` / `L-TYPE` / `L-BODY`)

### 1.1 Exposición

En `refine_item/mod.rs`:

```rust
pub(crate) mod dor;
```

`forge_pbi` consume vía `super::refine_item::dor::{dor_gaps, dor_ok, required_sections, canonicalize_item_type, resolve_item_type}`.

**Fallback (solo si el grafo de módulos lo exige):** extraer `dor.rs` a `handlers/dor.rs` (o `engine/dor.rs`) y reexportar desde `refine_item` sin cambiar semántica. Preferencia: **visibilidad `pub(crate)` in-place** (`L-REUSE`).

**Prohibido:** mutar títulos/orden de `required_sections`, lógica de `dor_gaps`/`section_body`, o comportamiento de `refine-item` más allá de la visibilidad (`L-SCOPE`).

### 1.2 Resolución de tipo en forja

```text
item_type = resolve_item_type(
  fm_type: Option<&str>,      // frontmatter `type` del borrador si existe
  fm_process: Option<&str>,   // frontmatter `process` o input `process`
  labels: &[],                // en preflight de forja: vacío salvo labels ya conocidos
  tracker_type_labels: None,
)
```

Precedencia alineada a DoR (`L-TYPE`):

1. `tipo` del input (`kaizen`\|`deuda`\|`spike`) si presente → tratar como `fm_type`.
2. Si el cuerpo/`raw_idea` trae frontmatter `type`, ese valor gana según `resolve_item_type`.
3. `process: bug-fix` → perfil `fix`.
4. Else canónica DoR → default `pbi`.

Aplicar siempre `canonicalize_item_type` antes de `dor_gaps`.

### 1.3 Cuerpo bajo DoR

El preflight corre sobre el **markdown compuesto candidato** a `create_issue`:

```text
draft = compose_item_markdown(fm_lines, title, raw_idea, forge_dialect)
```

- DoR inspecciona el **cuerpo** del draft (secciones `## …`), no el título nativo Linear.
- Si `dor_gaps(item_type, body) != []` → **error** `DOR_GAP:<Section>` (uno por hueco) → no `create_issue`.
- Sin reescritura LLM (`L-BODY`).

## 2. Módulo / superficie de preflight (`AC-1`…`AC-3`)

### 2.1 Ubicación

Preferente: funciones puras en `forge_pbi.rs` (o submódulo `forge_pbi/preflight.rs` si el fichero crece).

Firmas canónicas:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreflightIssue {
    pub code: String,    // p.ej. DOR_GAP:Fricción | YAML_DUPLICATE_KEY | DA2_INSTANCE_PATH | CATALOG_EFFORT | CATALOG_VALUE | EPHEMERAL_CAPSULE_COUNT
    pub message: String,
    pub path: Option<String>, // clave YAML o snippet
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgePreflightReport {
    pub ok: bool,
    pub errors: Vec<PreflightIssue>,
    pub warnings: Vec<PreflightIssue>,
    pub duplicate_matches: Vec<Value>, // mirrors prior forge / anti-dup info
}

pub(crate) fn run_forge_preflight(
    draft_markdown: &str,
    item_type: &str,
    duplicate_matches: Vec<Value>,
) -> ForgePreflightReport;
```

`ok == errors.is_empty()` (`L-DTO`). Warnings nunca vuelven `ok` a false (`L-WARN`).

### 2.2 Orden de ejecución en `forge_pbi::run` (`L-ORDER` / `L-DRY`)

```mermaid
flowchart TD
  A[Inputs: raw_idea + project_slug + título] --> B[forge_key + find_prior_forge]
  B --> C[Componer draft markdown]
  C --> D[run_forge_preflight]
  D --> E{dry_run?}
  E -->|true| F[Envelope DTO: ok/errors/warnings/duplicate_matches\ncreate_issue_invoked=false\n0 ledger / 0 PBI_Forged]
  E -->|false| G{errors?}
  G -->|sí| H[Envelope failure preflight\n0 create_issue]
  G -->|no| I{prior?}
  I -->|sí| J[idempotent-reuse — flujo actual]
  I -->|no| K[tracker_registration_phase / create_issue]\nL[ledger + PBI_Forged — flujo actual]
```

Reglas duras:

- Preflight **después** de validación mínima de inputs + `find_prior_forge` + contraste de refs, **antes** de `tracker_registration_phase`.
- Con `dry_run: true`: ejecutar anti-duplicados + preflight completo; **prohibido** `create_issue`, escritura ledger, emisión `PBI_Forged` / eventos de alta (`L-DRY`).
- Con prior reutilizable en modo escritura: preservar short-circuit actual; el preflight aún corre (diagnóstico) pero no fuerza nueva alta.

## 3. Validaciones deterministas del preflight

### 3.1 YAML estricto sin claves duplicadas (`AC-1` / `L-YAML`)

`serde_yaml` colapsa duplicados → **no** basta `from_str`.

Función pura sobre el bloque frontmatter del draft (texto entre el primer par `---`):

```text
reject_duplicate_frontmatter_keys(fm_text) -> Result<(), PreflightIssue>
```

Algoritmo cerrado (sin LLM):

1. Parsear líneas del mapeo top-level (ignorar comentarios `#`, líneas vacías).
2. Clave = texto antes del primer `:` en línea no anidada (indent 0). Valores multilínea/bloques `|`/`>`: consumir continuaciones indentadas sin contarlas como claves.
3. Si una clave top-level se repite → error `YAML_DUPLICATE_KEY` con `path: <clave>`.
4. Ejecutar **antes** de cualquier serialización/registro adicional.

No exigir rechazo de duplicados en mapeos anidados en Fase 1 (alcance: frontmatter top-level del borrador de forja).

### 3.2 Catálogo Fase 1 (`AC-1` / `L-CAT`)

Tras parse YAML (post-dup check), leer escalares:

| Clave | Si presente debe ser exacta |
|-------|-----------------------------|
| `effort_est` | `S` \| `M` \| `L` |
| `value_class` | `CAPACIDAD` \| `FRICCION` \| `BLINDAJE` \| `HIGIENE` |

- Ausencia de clave → **no** error (no inventar obligatoriedad).
- Valor fuera de catálogo → error `CATALOG_EFFORT` / `CATALOG_VALUE`.
- Comparación exacta (case-sensitive) tras `trim`.

Fuente de verdad de valores: laudo `L-CAT` / semilla; no ampliar catálogo en este PBI.

### 3.3 Gate DA-2 (`AC-1` / `L-DA2`)

Semántica del laudo: rechazar coincidencias de rutas de instancia sin prefijo oculto `.SddIA/`:

```text
patrón lógico: (?<!\.)SddIA/(telemetry|workspaces|radamanto|proofs)
```

Implementación compatible con crate `regex` (**sin lookbehind**):

1. Buscar ocurrencias de `SddIA/(telemetry|workspaces|radamanto|proofs)` (con resto de path opcional `/…`).
2. Para cada match en el draft completo (frontmatter + cuerpo): si el carácter inmediatamente anterior **no** es `.`, emitir error `DA2_INSTANCE_PATH`.
3. Rutas canónicas de código `SddIA/engine/...` u otras fuera del conjunto `{telemetry,workspaces,radamanto,proofs}` **no** disparan el gate.
4. `.SddIA/workspaces/...` es válido (el `.` precedente anula el disparo).

### 3.4 Recuentos efímeros de cápsulas (`AC-2` / `L-EPH`)

Ámbito: sección markdown cuyo título normalizado (lowercase) sea `criterios de aceptación` **si existe** en el cuerpo del draft (aunque el tipo DoR no la exija — p. ej. `kaizen` puede traerla). Si la sección no existe → no hay error L-EPH.

Detector determinista (fixtures sintéticos; **nunca** leer el recuento real del repo):

**Error `EPHEMERAL_CAPSULE_COUNT`** si, dentro de esa sección, co-ocurren en la misma línea o en ventana ±1 línea:

- un recuento fijo `\b\d+\s*/\s*\d+\b` (p. ej. `61/61`, `12 / 12`), **y**
- un ancla léxica de cápsula/binario/crate: `(?i)cápsula|capsula|capsule|binari[oa]s?|crate_count|binary_count|KA-TOR`.

**Formas aceptadas (no bloquean):** invariantes simbólicos sin fracción numérica efímera, p. ej.:

- `binary_count == crate_count`
- `stale_count: 0` / `missing_count: 0`
- `success: true` como aserción simbólica

Severidad: **error (bloquea alta)** (`L-EPH`). Warnings solo para heurísticas débiles que no cumplan el patrón duro (`L-WARN`); en Fase 1 el patrón duro basta.

## 4. Contrato `dry_run` (`AC-3` / `L-DRY` / `L-DTO`)

### 4.1 `forge-pbi.md`

Bump `version: 1.0.2` → **`1.0.3`**. Añadir input:

```yaml
- dry_run: 'Opcional bool (default false). Si true: preflight+anti-duplicados; 0 create_issue / 0 ledger / 0 PBI_Forged; DTO diagnóstico'
```

Actualizar `hash_signature` según política del códice al sellar el contrato.

Outputs adicionales documentados (modo dry_run / fallo preflight):

- `ok`, `errors`, `warnings`, `duplicate_matches`
- `create_issue_invoked: false` garantizado cuando `dry_run: true`

### 4.2 Lectura del input en `run`

```rust
let dry_run = inputs.get("dry_run").and_then(|v| v.as_bool()).unwrap_or(false);
```

Aceptar solo bool JSON; ausencia = `false`. No parsear strings `"true"` en Fase 1 (si llega string → tratar como inválido → error de input `DRY_RUN_TYPE` o ignorar según práctica existente de inputs tipados del handler; **preferir** error tipado claro en vacunas).

### 4.3 Envelope de diagnóstico

`data` mínimo:

```json
{
  "ok": false,
  "errors": [{"code": "DOR_GAP:Fricción", "message": "…"}],
  "warnings": [],
  "duplicate_matches": [],
  "create_issue_invoked": false,
  "dry_run": true
}
```

- `success` del envelope: `true` si `dry_run && ok` (diagnóstico limpio sin alta); `false` si hay errors (también en dry_run).
- Modo escritura (`dry_run=false`): ante errors de preflight → `success=false`, `create_issue_invoked=false`, mismos campos de diagnóstico; **no** invocar registro.
- Modo escritura OK → preservar shape actual de alta (`document_id`, `tracker_ref`, `create_issue_invoked`, …) sin romper consumidores; campos de preflight pueden omitirse o ir `ok: true, errors: []`.

`duplicate_matches`: proyectar info de `find_prior_forge` (p. ej. `{tracker_ref, document_id, forge_key}`) — informativo; no sustituye el short-circuit de reuso (`L-DTO`).

## 5. Oráculos mecánicos (`AC-4` / `L-TESTS`)

Vacunas unitarias Rust bajo `--lib` en `execute-process` (módulo `forge_pbi` / `preflight`), ejecutables vía `sddia-qa run-cargo-test` (**sin** `--test` ni bash crudo en MCP).

| ID | Caso | Expectativa |
|----|------|-------------|
| AC-1a | Draft `kaizen` sin `## Fricción` | `dor` gap → error; spy/harness: 0 `create_issue` |
| AC-1b | Frontmatter con `effort_est` duplicado | `YAML_DUPLICATE_KEY`; 0 alta |
| AC-1c | Cuerpo con ruta de instancia sin punto (`SddIA/` + `workspaces/foo`) | `DA2_INSTANCE_PATH`; `.SddIA/workspaces/foo` OK |
| AC-1d | `effort_est: XL` / `value_class: OTRO` | `CATALOG_*`; ausencia de clave OK |
| AC-2 | CA con `61/61` + “cápsulas” | `EPHEMERAL_CAPSULE_COUNT`; fixture con `binary_count == crate_count` OK |
| AC-3a | `dry_run: true` + draft inválido | DTO con errors; `create_issue_invoked==false` |
| AC-3b | `dry_run: true` + draft válido | `ok:true`; 0 `create_issue` / 0 ledger / 0 evento |
| AC-3c | `dry_run` ausente/`false` + OK | flujo normal (lab mock outbound) |
| AC-4 | Paridad documental | Invariantes simbólicos `KA-TOR-01`: `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` (sin recuentos N/N) |

Captura en rojo previa a cambios productivos: `docs/features/aut-184-forge-pbi-preflight-dryrun/oracle-red.log` (Ola 0 / Tekton).

## 6. Archivos locked (touch list)

| Path | Cambio |
|------|--------|
| `SddIA/engine/execute-process/src/engine/handlers/refine_item/mod.rs` | `pub(crate) mod dor;` |
| `SddIA/engine/execute-process/src/engine/handlers/forge_pbi.rs` (+ opcional `preflight` submodule) | `run_forge_preflight`, wire en `run`, `dry_run`, DTO, tests `--lib` |
| `SddIA/library/codexes/codex-software-engineering/process/forge-pbi.md` | v1.0.3 + input `dry_run` |
| `…/refine_item/dor.rs` | **sin cambio semántico** (solo consumo externo) |
| `item_lifecycle_frontmatter.rs` / `tracker_item_document.rs` | reutilizar; sin cambio de contrato salvo necesidad mínima de helper de split FM |

## 7. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan Diseño de Blueprint. Sin `*.json` paralelos de fase bajo `persist_ref`. **No** reescribir `_agent_handoff.md`.

## 8. Fuera de alcance (reafirmado)

- Honestidad semántica de talla / puntos ciegos de negocio (Tormentosa/Mayeuta).
- Cambios de comportamiento de `refine-item` salvo exposición de `dor`.
- Renderizador Linear / dialecto de proyección.
- Nuevos eventos EDA.
- Obligar `effort_est`/`value_class` cuando ausentes.
- Reabrir laudos `L-REUSE`…`L-SCOPE`.
