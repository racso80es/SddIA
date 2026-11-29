---
feature_name: aut-147-ppr-persist-ref-refactor-evidence
created: "2026-11-29"
process: bug-fix
branch_name: fix/aut-147-ppr-persist-ref-refactor-evidence
persist_ref: docs/fixes/aut-147-ppr-persist-ref-refactor-evidence
pbi_ref: AUT-147
tracker_ref: AUT-147
execution_id: "0dc13d72-9da3-4570-a92d-77d14ae7c03b"
---

# Objetivos — aut-147-ppr-persist-ref-refactor-evidence

## Misión

Corregir la higiene PPR → accept-pr cuando `persist_ref` no se infiere en ramas `refactor/`, el barrido de `diff_seal` alcanza `validacion.md` ajenos, y la prótesis Evidence Bridge invoca `git-manager` como tool. Blindar `delivery-snapshot-final` para que no incorpore mutaciones bajo `.SddIA/**` (salvo borrados explícitos) y retirar del árbol los cinco sellos filtrados en `543dea1b`.

## Alcance

SSOT Linear AUT-147 (padre AUT-131), base `35fe0941`. Sin `refine-item`. Fuera de alcance: AUT-143, AUT-141, AUT-145, AUT-146.

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Rutas desde `SddIA/core/cumulo.paths.json`.
- `docs/audits/AUT-147.md` permanece como peaje del `tracker_ref` (no es fuga `.SddIA`).
