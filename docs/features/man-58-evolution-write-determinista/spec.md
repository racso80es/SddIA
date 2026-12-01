---
feature_name: man-58-evolution-write-determinista
created: "2026-12-01"
process: feature
purpose: Especificación técnica — generación determinista de registros SddIA/evolution vía evolution-write + EvolutionIntentDto
base: main
branch_name: feat/man-58-evolution-write-determinista
persist_ref: docs/features/man-58-evolution-write-determinista
tracker_ref: MAN-58
document_id: PBI-EVOLUTION-WRITE-DETERMINISTA
execution_id: "69300554-bc05-4bd7-afa9-ed1f71533489"
status: diseno
---
# Especificación Técnica — man-58-evolution-write-determinista

## 0. Decisiones bloqueadas (no reabrir)

Hereda `clarify.md` **D-E1..D-E8** y `objectives.md` (AC `K-INTENT`/`K-WRITE`/`K-REL`/`K-ORDER`/`K-PROMPT`). Discriminadores fijados aquí sin reabrir decisiones:

| Discriminador | Valor |
|---------------|-------|
| Envelope `schema` | `sddia.evolution.intent` |
| SemVer inicial | `1.0.0` (alias documental `sddia.evolution.intent/1.0`) |
| Fichero schema | `SddIA/contracts/sddia.evolution.intent.schema.json` |
| DTO Rust | `EvolutionIntentDto` en `SddIA/sddia-io` (catálogo contracts/Imprenta MAN-57) |
| Subcomando host | `sddia-qa evolution-write` |
| Contrato de registro | `SddIA/evolution/evolution_contract.md` **v1.1.2** (sin fork) |
| Hash SSOT | `canonical_hash` de `sddia-evolution-register` / `evolution-rehash` (D-E4) |
| Universo `relacionado` | `git diff origin/main...HEAD` + L-EXCL/L-SELF (D-E3) |

Forma canónica del envelope de entrada (capa MAN-57):

```json
{ "schema": "sddia.evolution.intent", "version": "1.0.0", "data": { "title": "…", "motive": "…", "impact_summary": "…", "change_type": "modificacion" } }
```

## 1. Contrato de intención (`AC-1` / `K-INTENT`)

### 1.1 Schema + DTO (solo semántica)

| Pieza | Regla |
|-------|-------|
| Schema | Draft 2020-12 bajo `directories.contracts`; `required`: `title`, `motive`, `impact_summary`, `change_type` (strings no vacíos tras trim). |
| DTO | `EvolutionIntentDto { title, motive, impact_summary, change_type }` con `Serialize`/`Deserialize`/`JsonSchema`. |
| Prohibido en DTO/schema | `id_cambio`, UUID, `relacionado`, `hash_integrity`, `fecha`, `contrato_version`, `filename`, rutas de detalle. |
| Catálogo | Entrada en `ola0_schema_catalog` / paridad `verify-contracts-parity`; rama en `SddIA/sddia-io` `contracts` + `validate`. |
| Tipología (D-E2) | `change_type` → `tipo_operacion` ∈ {`alta`,`baja`,`modificacion`}; aliases legacy del contrato §3 (`feature`,`bug-fix`,`refactorizacion`, …) se proyectan con el mismo mapa; valor fuera de mapa → rechazo **antes** de escribir. |

### 1.2 Oráculo mecánico (`AC-1`)

```text
SddIA/target/debug/sddia-qa verify-contracts-parity --json
cargo test --manifest-path SddIA/Cargo.toml -p sddia-io evolution_intent::
```

- `verify-contracts-parity` incluye `sddia.evolution.intent` en `checked_schemas`.
- Test de deserialización/validación: payload con `hash_integrity` / `relacionado` / `id_cambio` inyectados en `data` → rechazo de contrato (`success: false` / error estructurado); **no** se silencian ni se copian al registro.

Captura en rojo Ola 0 (antes de materializar schema/DTO productivo): `docs/features/man-58-evolution-write-determinista/oracle-red.log` (KZ-PRM-01).

## 2. Cápsula host `evolution-write` (`AC-2` / `K-WRITE`)

### 2.1 Superficie CLI

| Pieza | Path / regla |
|-------|----------------|
| Subcomando | `sddia-qa evolution-write [--json] [--dry-run] [--request-file <path>]` (+ `SDDIA_CAPSULE_REQUEST` / stdin no-TTY, patrón Imprenta/`capsule-json-io`) |
| Registro | `usage()` + brazo `match` en `SddIA/tools/sddia-qa/src/main.rs`; módulo dedicado (p.ej. `evolution_write.rs`) u orquestación sobre `gate_evolution` **sin** segundo algoritmo de hash |
| Dependencia | Reusa `sddia-evolution-register` (render/propose) + persistencia host ya usada por `evolution-register` / `evolution-rehash` |

### 2.2 Pipeline atómico (D-E3 / D-E4)

1. Leer y validar envelope + `EvolutionIntentDto` (capa MAN-57).
2. Mapear `change_type` → `tipo_operacion` (D-E2); fallar temprano si inválido.
3. Generar UUID v4 → `id_cambio` = stem de `SddIA/evolution/<uuid>.md`.
4. Derivar `relacionado` exhaustivo (véase §3); si el universo material es vacío tras L-SELF → comportamiento alineado a contrato (sin forzar paths espurios).
5. Derivar `descripcion_breve` / cuerpo narrativo desde `title` / `motive` / `impact_summary` (host; el LLM no toca frontmatter).
6. `fecha` aportada por el host en el momento de escritura (ISO/`YYYY-MM-DD`); no viene del intent.
7. Ensamblar detalle canónico **v1.1.2** (`contrato_version: "1.1.2"`) y `hash_integrity` vía `canonical_hash` SSOT; YAML solo con `serde_yaml` / Imprenta.
8. Persistencia atómica: escribe `SddIA/evolution/<uuid>.md` **y** upsert de fila en `SddIA/evolution/Evolution_log.md` en la misma transacción lógica host (temp+rename / rollback). Fallo parcial → `success: false`, **cero** mutación residual; código documentado `EVOL_ATOMICITY` (sin alterar reason-codes de `gate-evolution`).
9. `--dry-run`: valida + calcula preview; **cero** escritura.

**Prohibido:** segundo `sha256` ad hoc (Python/`openssl`/LLM); segundo esquema de filename; que el caller aporte UUID/`relacionado`/`hash_integrity` como fuente de verdad (si llegan, se rechazan en capa intent).

### 2.3 Drift a corregir al orquestar

`render_detail` de la cápsula actual aún puede emitir `contrato_version: "1.1.1"`. Al cablear `evolution-write`, los registros **nuevos** deben salir en **1.1.2** (paridad con `evolution_contract.md`); sin migración histórica (D-E8).

### 2.4 Oráculo mecánico (`AC-2`)

```text
cargo test --manifest-path SddIA/Cargo.toml -p sddia-qa evolution_write::
```

- Intent válido → existe `SddIA/evolution/<uuid-v4>.md` + fila en `Evolution_log.md`; respuesta `success: true` con `id_cambio`.
- Intent inválido / fallo a mitad → `success: false` y aserción de **cero** mutación en disco (detalle e índice).

## 3. Derivación de `relacionado` (`AC-3` / `K-REL`)

### 3.1 Reglas (host, no cápsula verdict)

La cápsula `sddia-evolution-register` **no** hace Git. El host de `evolution-write`:

1. Obtiene paths via evidencia/`skill:git-manager` o API host ya usada por `gate-evolution` para `git diff origin/main...HEAD` (name-only).
2. Filtra no-materiales / volátiles / untracked / `compiled_capsules` según contrato §7.
3. Aplica **L-EXCL / L-SELF**: excluye `directories.evolution/**` (y exenciones ya vigentes del gate, p.ej. `SddIA/core/eda-coverage.json` si aplica al mismo criterio de materialidad).
4. El 100 % de paths materiales restantes entra en `relacionado` (sin listas ad hoc en hooks).
5. Reutiliza helpers existentes de cobertura/`suggest_relacionado_complements` cuando existan; no fork de la semántica del gate.

### 3.2 Oráculo mecánico (`AC-3`)

```text
# Fixture multi-path (≥2 paths materiales fuera de directories.evolution/**)
SddIA/target/debug/sddia-qa evolution-write --json --request-file <fixture-intent.json>
SddIA/target/debug/sddia-qa gate-evolution --json --range
```

- Aserción: `relacionado` cubre el 100 % de esas rutas.
- `gate-evolution` → `EVOL_OK` a la primera (sin cambio de reason-codes).

## 4. Orden en `delivery-close-cycle` (`AC-4` / `K-ORDER`)

### 4.1 Estado actual (fricción)

Runtime: `SddIA/engine/execute-process/src/engine/delivery_close.rs` + `phase_capsules.rs`.  
Hoy: aduana evolution = solo `gate-evolution` (no materializa) → … → **Sello diff validacion** (`diff_digest` en `validacion.md`). Si el alta ocurre después del sello → bucle de resello.

### 4.2 Cambio requerido (D-E6)

| Cambio | Detalle |
|--------|---------|
| Codex | `SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md` — fase explícita de materialización evolution **antes** del sello `diff_digest`. |
| Engine | Nueva fase/handler (o extensión de la aduana) que invoca `sddia-qa evolution-write` cuando falte registro material, o documenta el prerequisito + commit vía `skill:git-manager` **antes** de `capsule_diff_seal_validacion`. |
| Invariante | Registro evolution materializado **y** presente en el árbol commitado **antes** del cálculo final de `diff_digest`. Prohibido un segundo ajuste de `diff_digest` motivado solo por el alta del propio registro. |
| Genoma | Mutaciones de proceso indexado vía `entity-manager` (DA-2) cuando el artefacto esté indexado. |

### 4.3 Oráculo mecánico (`AC-4`)

```text
cargo test --manifest-path SddIA/Cargo.toml -p execute-process delivery_close_evolution_before_digest::
# y/o smoke documentado en docs/features/man-58-evolution-write-determinista/
```

Expectativa: secuencia observable evolution → digest; ausencia de commit/reseal extra de `diff_digest` causado únicamente por el alta evolution.

## 5. Prompts / contratos de proceso (`AC-5` / `K-PROMPT`)

### 5.1 Superficies a retocar (D-E5 / D-E7)

| Path | Cambio |
|------|--------|
| `SddIA/norms/sddia-evolution-sync.md` | Única vía de materialización nueva = `sddia-qa evolution-write` + intent JSON; veto de redacción manual de mecánicos. |
| `SddIA/skills/sddia-evolution-register.md` | Documentar que `relacionado`/`hash_integrity`/UUID los deriva el host `evolution-write`; `evolution-register` queda como capa interna/orquestada, no como I/O manual del LLM. |
| `SddIA/agents/cumulo.instructions.json` (y planes/cierre tipificados que empujen alta a mano) | Apuntar a `evolution-write`; eliminar instrucciones de «escribe el md de evolution / inventa hash». |
| `delivery-close-cycle.md` | Alinear con §4 (fase write antes de digest). |

Mutaciones de genoma indexado (`SddIA/process/`, `SddIA/agents/`, …) **solo** vía `./sddia-run.sh --process entity-manager` (DA-2).

### 5.2 Oráculo mecánico (`AC-5`)

```text
# Gate/búsqueda determinista sobre corpus tocado (sin literales de instrucción manual de mecánicos)
rg -n -e 'redacta.*hash_integrity' -e 'escribe.*relacionado' -e 'UUID v4 a mano' SddIA/norms SddIA/skills SddIA/agents SddIA/library/codexes || true
```

Más aserción positiva: el corpus actualizado referencia `evolution-write` / `sddia.evolution.intent`. Diff de genoma con `handoff_hash_signature` distinto cuando aplique entity-manager.

## 6. Criterios de aceptación y oráculos

| AC | Clave | Oráculo mecánico ejecutable |
|----|-------|-----------------------------|
| **AC-1** | `K-INTENT` | `sddia-qa verify-contracts-parity --json` incluye intent; test rechazo de campos mecánicos en DTO |
| **AC-2** | `K-WRITE` | `cargo test -p sddia-qa evolution_write::` — alta atómica / cero mutación en fallo |
| **AC-3** | `K-REL` | Fixture multi-path + `gate-evolution --json --range` → `EVOL_OK` + cobertura 100 % `relacionado` |
| **AC-4** | `K-ORDER` | Test/smoke secuencia DCC: evolution → digest; sin resello solo por alta evolution |
| **AC-5** | `K-PROMPT` | Búsqueda determinista sin literales de redacción manual de mecánicos; punteros a `evolution-write` |

Protocolo Ola 0: oráculos en rojo en `oracle-red.log` **antes** de cambios productivos (KZ-PRM-01).

## 7. Fuera de alcance (reafirmado — D-E8)

- Migración/reescritura del universo histórico `SddIA/evolution/`.
- Reabrir MAN-57 (Imprenta/envelope/paridad base).
- Cambiar reason-codes o semántica de `gate-evolution`.
- Autorizar a agentes a completar mecánicos «si falla la cápsula».
- Fork de `canonical_hash` o del esquema de filename UUID v4.
