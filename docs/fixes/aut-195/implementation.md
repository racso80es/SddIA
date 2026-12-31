---
feature_name: aut-195
process: bug-fix
agent: tekton
execution_id: "54330caa-960b-4514-9485-dc0387ea5618"
persist_ref: docs/fixes/aut-195
branch_name: fix/aut-195
pbi_ref: AUT-195
---

# Implementation — AUT-195

## Cambios realizados

### `SddIA/sddia-io/src/lib.rs`
- `pub fn emit_response<T: Serialize>(response: &SddiaResponse<T>) -> !` delegando en `emit()` privado (sobre con `result` y código de salida coherente).
- `emit()` anotado `-> !` para propagar divergencia; `emit_success` / `emit_error` sin cambio de firma.

### `SddIA/skills/git-manager`
- Nuevo `src/envelope.rs`: `envelope`, `os_exit_code`, `outer_error_string`, `finish_ok`; tests unitarios AC-5.
- `src/main.rs`: `mod envelope`; `ok` → `envelope::finish_ok`; identidad git en test de checkout (entorno sin `user.*` global).
- `tests/commit_summary.rs`: AC-7 — fallo de root commit propaga `success:false` y `code != 0` en exterior.
- Nuevo `tests/envelope_failure.rs`: AC-6 — `status` éxito, `get_last_commit` ref inválida, `commit` bloqueado por `pre-commit`.

## Criterios de aceptación

| ID | Estado |
|----|--------|
| AC-1..AC-7 | Cubiertos por código + tests ejecutados (véase `execution.md`) |
| AC-8 | `sddia-io` y tests filtrados `git-manager` OK; `execute-process` filtro `git_manager` OK; recompilación release `git-manager` pendiente de pipeline local |
