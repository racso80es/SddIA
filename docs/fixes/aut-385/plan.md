---
feature_name: aut-385
created: "2027-01-02"
process: bug-fix
phase: design
agent: dedalo
branch_name: fix/aut-385
persist_ref: docs/fixes/aut-385
pbi_ref: AUT-385
tracker_ref: AUT-385
execution_id: "9443fb5c-ce4e-4d88-9d1f-7f72e8e373da"
phases: [L0, L1, L2, L3, L4]
---

# Plan — AUT-385

Orden estricto: **L0 → L1 → L2 → L3 → L4**. Ola 0 captura rojo **antes** de mutar `capsule_ops.rs` y `extract_execution_payload_from_md`. Contrato: `docs/fixes/aut-385/spec.md`.

| Fase | Nombre | Intent | Delegates | Estado |
|------|--------|--------|-----------|--------|
| L0 | Ola 0 oráculo rojo | Añadir tests `aut385_*` (cápsula + `--lib`) que fallen en HEAD; volcar `oracle-red.log`; reejecutar baseline de diseño | tekton | pending |
| L1 | Close en Write/Patch Validacion | Tras Write/PatchState exitoso de `ArtifactSlot::Validacion`, invocar `close_objectives_criteria_from_validacion` fail-closed e idempotente | tekton | pending |
| L2 | Acotar extractor execution | Excluir tablas bajo `## Git` y filas ajenas a tareas/fases; no cambiar `parse_table_rows` global ni `extract_plan` | tekton | pending |
| L3 | Tests AC-1..AC-2 | Cápsula: Write/Patch APTO cierra, NO_APTO deja open, idempotencia; `--lib`: Git primero/después, Oráculos, frontmatter inline | tekton | pending |
| L4 | Higiene P7 / KA-TOR-01 | Suites verdes; P7; recompilar cápsula y dependientes; `verify-compiled-capsules`; persist `implementation.md` + `execution.md` + `oracle-green.log` | tekton | pending |
