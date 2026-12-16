---
feature_name: aut-270
created: "2026-12-16"
process: bug-fix
branch_name: fix/aut-270
persist_ref: docs/fixes/aut-270
tracker_ref: AUT-270
agent: tekton
status: forge-complete
execution_id: "1495d4cb-c987-4c7a-a3f5-e9f30d6693d7"
---

# Implementation — AUT-270

Helper de biblioteca `sddia_qa::rollup_path` delega en `execute_process::engine::diff_seal::path_for_json`. Si el resultado sigue siendo absoluto de host o el path no está bajo el repo, devuelve `None` y el emisor corta con código 1 sin volcar la ruta. `relativize_rollup_path_fields` aplica la misma regla a cada clave `rollup_path` del árbol JSON, incluida la que viaja dentro de `pipeline`.
