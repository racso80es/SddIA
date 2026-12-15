---
feature_name: aut-257-capabilities-manifest
created: "2026-12-15"
process: feature
persist_ref: docs/features/aut-257-capabilities-manifest
tracker_ref: AUT-257
execution_id: "d3ec62ee-fbf0-41cf-bcd3-ba2b5ccbdabc"
agent: tekton
status: forged
---

# Implementación — AUT-257

## Regla de descubrimiento

`collect_manifest` lee `cumulo.paths.json` con `load_paths_config` y valida raíces con `load_compiled_capsule_roots`. Los `items` son crates con `Cargo.toml` y `src/main.rs` a un nivel bajo la unión de `execution_capsules` y las raíces de escaneo de `verify_compiled_capsules`. El recuento no está hardcodeado.

`elf_rel` se arma con el `native_root` relativo del cúmulo y el primer profile que tenga fichero. Un `SddIA/` consecutivo duplicado se colapsa.

`uuid` sale del frontmatter del genoma `{slug}.md` si existe; si no, UUID v5 del namespace documental `sddia.capability.core` más el slug.

`qa_commands` sale de `qa_command_slugs()` (tabla constante alineada al `match` del binario), `origin=core`, `mode=sync`, versión `CARGO_PKG_VERSION`.

## verify-tools-index

`collect_report` y `run(repo, json_out)` viven en la lib. Con `--json`, hallazgos solo en stdout. Sin flag, `verify-tools-index: OK` o `FAILED` en stderr, paridad de texto.

## Módulos

`gate_capsule_kind` y `verify_tools_index` se exportan desde `lib.rs` para que `--lib` cubra el informe sin duplicar el escáner.
