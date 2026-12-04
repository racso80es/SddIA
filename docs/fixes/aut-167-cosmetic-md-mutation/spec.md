---
feature_name: aut-167-cosmetic-md-mutation
created: "2026-12-04"
process: bug-fix
branch_name: fix/aut-167-cosmetic-md-mutation
persist_ref: docs/fixes/aut-167-cosmetic-md-mutation
document_id: PBI-CORE-FIX-COSMETIC-MD-MUTATION
tracker_ref: AUT-167
execution_id: "e607c45b-eed5-4ab8-8931-b11cca5daeba"
delivery_mode: branch_pr
base: main
---

# Spec — AUT-167 mutación cosmética de genomas `.md` en ignición

## Problema

Tras arrancar con `start-sddia.sh`, los genomas

- `SddIA/daemons/event-watcher.md`
- `SddIA/tools/iota-immutable-publisher.md`
- `SddIA/tools/send-telegram-notification.md`
- `SddIA/tools/telegram-gateway.md`

quedan modificados en el worktree:

1. `hash_signature: "sha256:<H>"` → `hash_signature: sha256:<H>` (pérdida de comillas; viola Filtro A).
2. `source_sha256` cambia de valor (digest de bundle distinto del anclado).

Verificado en `main` @ `3c6bb821`. Impacto: ramas de entrega sucias, ruido en diffs y restauraciones manuales. Viola **DA-2** (arranque no muta genoma; solo testigos) y **MAN-30** (escritura de genoma solo vía `entity-manager` / Forja).

## Causa raíz

| Pieza | Hecho |
|-------|--------|
| Caller único sucio | `start-sddia.sh` L182: `--seal-capsules` con `"write_genome":true` y `names` = exactamente esos 4 órganos. L176 y L185 ya usan `write_genome:false`. |
| Resto de callers limpios | `SddIA/scripts/sync-live-organs.sh` L54: `write_genome:false`. `runtime_recycle` delega a `capsule_seal::run_batch` sin forzar escritura de genoma en el flujo de arranque. |
| Sellado | `capsule_seal::seal_one` (`capsule_seal.rs` ≈L89): si `write_genome` → `patch_genome_source_sha256` (≈L118). |
| Re-serialización YAML | `patch_genome_source_sha256` (`forges/common.rs` ≈L1261): `split_md_frontmatter` → `serde_yaml::from_str` → inserta `source_sha256` → `serde_yaml::to_string` → `join_md_frontmatter` → rewrite. La re-serialización **elimina comillas** de `hash_signature` y reordena/normaliza el frontmatter. |
| Digest distinto | `compute_bundle_source_digest` (`capsule_digest.rs` ≈L173) produce un `source_sha256` distinto del versionado → cada arranque reescribe el valor. |
| Default inseguro | `run_batch` (`capsule_seal.rs` ≈L219–222): `bool_input(..., "write_genome", true)` → omitir la clave implica **escribir genoma** (opt-out implícito). |

Cadena: `start-sddia.sh` L182 → `--seal-capsules` → `run_batch` (`write_genome=true`) → `seal_one` → `patch_genome_source_sha256` (round-trip YAML) → worktree sucio.

## Solución

Fix quirúrgico en tres capas (script + default fail-closed + patcher byte-safe). Sin forja genómica ni blueprint de proceso nuevo. El anclaje de `source_sha256` en genoma queda **solo** en flujos gobernados (`entity-manager` / `run_entity_anchor`).

### L1 — Ignición sin mutar genoma (`start-sddia.sh`)

En `_ensure_orchestrator`, invocación L182:

```text
"write_genome":true  →  "write_genome":false
```

Mantener `write_witness:true` y el mismo `names` (testigos ELF sí; genoma no). Alinear con L176/L185 y con `sync-live-organs.sh`.

### L2 — Patcher línea-única (`forges/common.rs`)

Reescribir `patch_genome_source_sha256` para **no** usar `serde_yaml::{from_str,to_string}`:

1. Leer el fichero como texto.
2. Localizar el bloque frontmatter (`---` … `---`) sin alterar cuerpo MD.
3. Si existe línea `^source_sha256\s*:` dentro del frontmatter → reemplazar **solo esa línea** por `source_sha256: <digest>` (digest ya validado con prefijo `sha256:`).
4. Si no existe → insertar esa línea inmediatamente antes del `---` de cierre, sin reordenar el resto.
5. Preservar **byte a byte** el resto del frontmatter (incl. `hash_signature: "sha256:…"` con comillas) y el body.
6. Conservar validación actual: digest vacío o sin prefijo `sha256:` → error.

No tocar otros patchers que sí re-serializan YAML de forma consciente (`patch_process_phases_update`, etc.).

### L3 — Default fail-closed (`capsule_seal.rs`)

En `run_batch`:

```text
bool_input(inputs, "write_genome", true)  →  bool_input(inputs, "write_genome", false)
```

Opt-in explícito. `run_entity_anchor` **mantiene** default `write_genome=true` (flujo gobernado entity-manager / seal-anchor); no cambiar su semántica.

### L4 — Tests rojo→verde

| ID | Dónde | Caso | Expectativa |
|----|-------|------|-------------|
| T1 | `forges/common.rs` | Fixture MD con `hash_signature: "sha256:dead…"` + `source_sha256` previo; `patch_genome_source_sha256` | Solo cambia la línea `source_sha256`; `hash_signature` sigue con comillas; resto del frontmatter idéntico byte a byte |
| T2 | `forges/common.rs` | Fixture sin clave `source_sha256` | Se inserta la línea; `hash_signature` quoted intacto |
| T3 | `forges/common.rs` | Digest inválido (sin `sha256:`) | `Err`; fichero intacto |
| T4 | `capsule_seal.rs` | `run_batch` con inputs **sin** `write_genome` (tempdir + genoma stub + ELF stub si hace falta, o assert del default vía helper/`bool_input` expuesto en test) | No escribe/altera genoma (`write_genome` efectivo = `false`) |
| T5 | `capsule_seal.rs` | `run_batch` con `"write_genome": true` explícito | Opt-in sigue disponible (no romper seal-anchor / usos conscientes) |

Oráculo: `cargo test -p execute-process --lib` filtrando nombres nuevos (`patch_genome_source_sha256_*`, `run_batch_write_genome_default_*`).

## Criterios de aceptación

| ID | Criterio |
|----|----------|
| AC-1 | `start-sddia.sh` no contiene ninguna invocación `--seal-capsules` con `"write_genome":true` (L182 → `false`, alineado con L176/L185). |
| AC-2 | `patch_genome_source_sha256` parchea solo la línea `source_sha256` preservando el resto del frontmatter byte a byte (sin re-serializar YAML); test con `hash_signature` entre comillas en verde. |
| AC-3 | `run_batch` sin `write_genome` explícito no escribe genoma (default `false`, opt-in). |
| AC-4 | Tras arrancar el runtime sobre `main` limpio, `git status --porcelain -- SddIA/` queda vacío respecto a los 4 genomas listados. |
| AC-5 | Tests rojo→verde en `capsule_seal.rs` y `forges/common.rs` (T1–T5) con evidencia en `validacion.md`. |

## Fuera de alcance

- Paridad de runtime / `SDDIA_ALLOW_STALE_RUNTIME` (AUT-142).
- `recalc-process-hash-signatures`.
- Telemetría estructurada (AUT-163).
- Restaurar comillas Filtro A en los 4 genomas ya versionados sin comillas (higiene opcional; no bloquea AC-1…AC-5 si el arranque ya no muta).
- Cambiar default de `run_entity_anchor` / seal-anchor.
- Reescribir `{persist}/_agent_handoff.md` entero.
- Semillas Kaizen en `docs/todos/` (solo `agent:cumulo` / evento).

## Touchpoints (Tekton)

| Archivo | Cambio |
|---------|--------|
| `start-sddia.sh` | L182: `write_genome:false`. |
| `SddIA/engine/execute-process/src/forges/common.rs` | `patch_genome_source_sha256` línea-única; tests T1–T3. |
| `SddIA/engine/execute-process/src/engine/capsule_seal.rs` | Default `write_genome=false` en `run_batch`; tests T4–T5. |
| Documental bajo `docs/fixes/aut-167-cosmetic-md-mutation/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores. |

## Nota blueprint

No se emite `plan.md`: fix quirúrgico sin blueprint genómico; este `spec.md` es el contrato suficiente para Tekton.
