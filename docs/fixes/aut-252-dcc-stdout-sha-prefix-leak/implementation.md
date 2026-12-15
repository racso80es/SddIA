---
feature_name: aut-252-dcc-stdout-sha-prefix-leak
created: "2026-12-15"
process: bug-fix
phase: execution
branch_name: fix/aut-252-dcc-stdout-sha-prefix-leak
persist_ref: docs/fixes/aut-252-dcc-stdout-sha-prefix-leak
tracker_ref: AUT-252
document_id: PBI-CORE-DCC-STDOUT-SHA-PREFIX-LEAK
execution_id: "6048956a-59fb-4034-b9d8-8f5e0e5aa493"
agent: tekton
---

# Implementation — AUT-252

## F1 — Captura silenciosa (AC-1)

- Helper privado `remote_tracking_ref_exists(repo, origin_ref)` en `phase_capsules.rs`.
- Sonda: `git rev-parse --verify --quiet` con `.stdout(Stdio::null()).stderr(Stdio::null()).status()`.
- `capsule_delivery_impact_assessment` usa el helper; ya no hereda stdout/stderr del padre.

## F2 — Observabilidad early-return + vacuna (AC-3)

- Early-return de `diff_name_only` Err incluye `"ref_spec": ref_spec` (sin cambiar `impact`/`status`).
- Test `--lib`: `aut252_impact_assessment_origin_ref_spec_silent_stdio`.
  - TempDir git + `update-ref refs/remotes/origin/main HEAD`.
  - Assert helper true/false; contraste leaky `.output()` (SHA 40-hex) vs `Stdio::null` (stdout vacío).
  - Captura del fd 1 del padre durante `capsule_delivery_impact_assessment`: el SHA-40 no aparece.
  - Fallback sin `origin/main`: `ref_spec == "main...HEAD"`.
  - Basenames del temp repo `<= 128` B.
  - Assert `ref_spec == "origin/main...HEAD"` vía handler (RAII sobre `SDDIA_LAB_SKIP_IMPACT_ASSESSMENT`).

## F3 — AC-2

- Inventario post-fix: única `.status()` productiva en el camino DCC de `phase_capsules.rs` = helper silencioso.
- Resto de `.status()` solo bajo `#[cfg(test)]`.
