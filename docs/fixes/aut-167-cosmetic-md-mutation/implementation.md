---
feature_name: aut-167-cosmetic-md-mutation
created: "2026-12-04"
process: bug-fix
branch_name: fix/aut-167-cosmetic-md-mutation
persist_ref: docs/fixes/aut-167-cosmetic-md-mutation
tracker_ref: AUT-167
execution_id: "e607c45b-eed5-4ab8-8931-b11cca5daeba"
agent: tekton
phase: Ejecución
---

# Implementation — AUT-167

## Resumen

Fix quirúrgico en tres capas para que el arranque no mute genomas `.md`:

1. **L1** `start-sddia.sh`: invocación `--seal-capsules` de los 4 órganos con `write_genome:false` (testigos sí).
2. **L2** `patch_genome_source_sha256`: parche línea-única de `source_sha256` sin re-serializar YAML (preserva `hash_signature` con comillas y el resto del frontmatter byte a byte).
3. **L3** `run_batch`: `RUN_BATCH_WRITE_GENOME_DEFAULT = false` (opt-in). `run_entity_anchor` conserva default `true`.

## Touchpoints (materializados)

| Archivo | Cambio |
|---------|--------|
| `start-sddia.sh` | AC-1: L182 → `write_genome:false`; ninguna invocación `--seal-capsules` con `true`. |
| `SddIA/engine/execute-process/src/forges/common.rs` | AC-2: patcher sin `serde_yaml` round-trip; tests T1–T3 en `mod tests`. |
| `SddIA/engine/execute-process/src/engine/capsule_seal.rs` | AC-3: default false + tests T4–T5. |

## Detalle L2

Algoritmo de `patch_genome_source_sha256`:

1. Validar digest no vacío con prefijo `sha256:` (si falla → `Err`, fichero intacto).
2. Localizar frontmatter `---` … `\n---` sin normalizar el resto del fichero.
3. Si hay línea `^source_sha256\s*:.*$` → reemplazar solo esa línea.
4. Si no → insertar `source_sha256: <digest>` antes del cierre.
5. Reconstruir: BOM opcional + prefijo + interior + sufijo (body intacto).

## Tests (AC-5 — fuente lista; ejecución en validación)

| ID | Nombre | Esperado |
|----|--------|----------|
| T1 | `patch_genome_source_sha256_preserves_quoted_hash_signature` | Solo cambia `source_sha256`; comillas intactas |
| T2 | `patch_genome_source_sha256_inserts_missing_key` | Inserta línea; `hash_signature` quoted intacto |
| T3 | `patch_genome_source_sha256_rejects_invalid_digest` | `Err`; fichero intacto |
| T4 | `run_batch_write_genome_default_is_false` | Default efectivo `false` |
| T5 | `run_batch_write_genome_opt_in_explicit_true` | Opt-in `true` disponible |

Oráculo: `cargo test -p execute-process --lib` filtrando `patch_genome_source_sha256_` / `run_batch_write_genome_`.

## Fuera de alcance

AUT-142, AUT-163, `recalc-process-hash-signatures`, default de `run_entity_anchor`.
