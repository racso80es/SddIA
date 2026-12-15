---
feature_name: aut-252-dcc-stdout-sha-prefix-leak
created: "2026-12-15"
process: bug-fix
phase: design
branch_name: fix/aut-252-dcc-stdout-sha-prefix-leak
persist_ref: docs/fixes/aut-252-dcc-stdout-sha-prefix-leak
tracker_ref: AUT-252
document_id: PBI-CORE-DCC-STDOUT-SHA-PREFIX-LEAK
execution_id: "6048956a-59fb-4034-b9d8-8f5e0e5aa493"
priority: high
effort_est: S
value_class: BLINDAJE
delivery_mode: branch_pr
base: main
baseline_sha: "516a54f8"
agent: dedalo
status: design-ready
norm_ref: features-documentation-pattern
related:
  - delivery-close-cycle
  - execute-process
---

# Spec — AUT-252: fuga de SHA en stdout (`capsule_delivery_impact_assessment`)

Entrada: `objectives.md` + semilla orquestador + PBI `AUT-252` (`item.md` / `item.refined.md` refine `2658df9e-…`).
Esfuerzo **S / BLINDAJE**. **No** se emite `plan.md`: un único touchpoint productivo + vacuna `--lib`; este `spec.md` es contrato suficiente para Tekton.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — misión / rama / `execution_id` / `persist_ref` |
| Semilla orquestador + PBI AUT-252 | OK — síntoma, repro, AC-1..4, evidencia locked |
| Código vivo `phase_capsules.rs` (`capsule_delivery_impact_assessment`) | OK — anclas abajo (líneas actuales ≠ snapshot refine) |
| Inventario `.status()` producción en `phase_capsules.rs` | OK — **única** llamada productiva `.status()` = sonda `rev-parse` |
| Corrida `--lib` / KA-TOR-01 en esta sesión Dedalo | **No materializada** — aduana shell MCP no expone `cargo`/`sddia-qa`/`rg` aquí; Ola 0/cierre en Ejecución (Tekton/Argos) |

## Problema

En `delivery-close-cycle` con `source_process ∈ {feature, bug-fix, refactorization}`, `execute-process` emite a **stdout** una línea previa con un SHA hex de 40 caracteres (no JSON) **antes** del sobre JSON final. Eso rompe el contrato de parseo estricto de `stdout` como JSON único (CI/QA, scripts, invocadores programáticos).

## Reproducción (locked)

Baseline refine: `main @ 516a54f8` (SHA completo observado `516a54f8ff5a22d92800686ecc231f5d41f1fa94`).

```text
# Camino: Impacto SddIA condicional → capsule_delivery_impact_assessment
git rev-parse --verify --quiet origin/<target>
# Si la ref existe: Git imprime el SHA a stdout (--quiet solo silencia el error si NO existe).
# Con Command::…status() sin Stdio::null / sin .output(), el hijo hereda stdout del padre.
```

## Causa raíz

| Pieza | Hecho verificado (código vivo) |
|-------|--------------------------------|
| Handler | `capsule_delivery_impact_assessment` — `phase_capsules.rs` **L1264–1384** |
| Sonda | `Command::new("git").args(["rev-parse", "--verify", "--quiet", &origin_ref]).current_dir(repo).status()` — **L1288–1293** |
| Semántica Git | `--quiet` en `rev-parse --verify` **no** suprime el SHA cuando la ref existe; solo omite mensaje de error si falta |
| Fuga | `.status()` sin redirigir stdio → el hijo **hereda** stdout/stderr de `execute-process` |
| Efecto | Prefijo SHA no-JSON delante del sobre final de `delivery-close-cycle` |
| `ref_spec` | Lógica correcta: `origin/<target>...HEAD` si existe; si no `<target>...HEAD` — el bug es colateral de I/O, no de resolución |
| Diff | Tras la sonda, `invoke_git_manager(…, "diff_name_only", {ref_spec})` ya es cápsula (sin heredar stdout) |
| AC-2 pre-check | Antes de `#[cfg(test)]` (~L2351), la **única** `.status()` productiva en este archivo es L1291; otros `Command` usan `.output()` / spawn |

Cadena:

```text
source_process elegible
  → origin_ref = origin/<target>
  → git rev-parse --verify --quiet origin/<target>  // .status() hereda stdout
  → SHA 40-hex impreso en stdout del padre
  → JSON final de execute-process queda contaminado
```

Nota de anclas: el refine citaba L1280–1286 @ `516a54f8`; en el árbol leído para este diseño la sonda está en **L1288–1293** (función desde L1264). Tekton debe anclar al símbolo/`rev-parse`, no a números fósiles.

## Directrices (D1–D6)

| ID | Decisión |
|----|----------|
| **D1** | Fix mínimo: **no heredar** stdout/stderr del padre. Preferido: `.stdout(Stdio::null()).stderr(Stdio::null()).status()`. Aceptable: `.output()` y usar solo `status.success()` (descarta el buffer). **Prohibido** dejar `.status()` con stdio heredado. |
| **D2** | Extraer helper privado `fn remote_tracking_ref_exists(repo: &Path, origin_ref: &str) -> bool` (nombre libre si preserva semántica) usado solo por `capsule_delivery_impact_assessment`, para vacunar sin acoplar al resto del handler. |
| **D3** | **No** migrar esta sonda a `git-manager` en este fix (ya se usa para `diff_name_only`). Evita ampliar superficie/cápsulas. Si en el futuro hay verbo `rev_parse`/`ref_exists`, será Kaizen aparte. |
| **D4** | Semántica de `ref_spec` e impacto SddIA **intacta**. No tocar skip `SDDIA_LAB_SKIP_IMPACT_ASSESSMENT` ni el filtro de `source_process`. |
| **D5** | Vacuna `--lib` (Principio VII) vía `sddia-qa run-cargo-test`. Sin `#[ignore]`. Sin `SDDIA_LAB_SKIP_*` nuevos para ocultar el bug. |
| **D6** | Cierre: build release **acotado** (`-p execute-process`, **PROHIBIDO** `--workspace`), sellado de cápsulas tocadas, `KA-TOR-01` verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). Git solo `skill:git-manager`. KM/`docs/todos/`: solo Cúmulo / `Kaizen_Alert_Required`. |

## Solución

### F1 — Captura silenciosa (productivo)

En `phase_capsules.rs`:

1. Añadir `use std::process::Stdio;` (o path equivalente ya presente).
2. Introducir helper:

```text
remote_tracking_ref_exists(repo, origin_ref) -> bool
  Command::new("git")
    .args(["rev-parse", "--verify", "--quiet", origin_ref])
    .current_dir(repo)
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .status()
    .map(|s| s.success())
    .unwrap_or(false)
```

3. Sustituir el bloque L1288–1293 por `if remote_tracking_ref_exists(repo, &origin_ref) { … }`.

### F2 — Vacuna unitaria (AC-3)

Bajo `#[cfg(test)]` en el mismo módulo (o módulo de tests del crate `execute-process`):

1. **TempDir** git: `git init`, identity local, commit seed, `git update-ref refs/remotes/origin/main HEAD` (o equivalente que materialice `origin/main` sin red).
2. Assert helper → `true` con `origin/main`; con ref remota ausente → `false`.
3. Llamar `capsule_delivery_impact_assessment` con `source_process: "feature"` (o `bug-fix`), `target_branch: "main"`, `SDDIA_LAB_SKIP_IMPACT_ASSESSMENT` **unset**.
4. Assert `out["ref_spec"] == "origin/main...HEAD"` cuando la remota existe.
   - Si `invoke_git_manager("diff_name_only")` falla en TempDir y el early-return **no** incluye `ref_spec` hoy (L1305–1312), Tekton debe **añadir** `"ref_spec": ref_spec` a ese JSON de error (cambio mínimo de observabilidad, sin cambiar `impact`/`status`) **o** seedear layout/cápsula para que `diff_name_only` responda — preferir incluir `ref_spec` en el early-return para no depender de binarios en `--lib`.
5. Silencio stdout del **padre**: garantía estructural por `Stdio::null()` (D1). Complemento opcional: test que ejecute el mismo `Command` **sin** null y demuestre SHA en `Output.stdout`, vs helper con null (no herencia). No exigir captura frágil del stdout global del harness `libtest`.

Nombre sugerido: `aut252_impact_assessment_origin_ref_spec_silent_stdio`.

### F3 — AC-2 + verificación / sellado

| Paso | Acción |
|------|--------|
| Review AC-2 | Confirmar 0 `.status()` productivos heredando stdio en el camino DCC de `phase_capsules.rs` (post-fix solo helper silencioso; resto tests) |
| Ola 0 | Filtro vacuna (rojo si aún no parche) → opcional `{persist_ref}/oracle-red.log` |
| Ola 1 | `sddia-qa run-cargo-test -- -p execute-process --lib <filtro aut252>` verde |
| Release | `RUSTFLAGS="-D warnings" CARGO_TARGET_DIR=SddIA/target cargo build --release -p execute-process` (sin `--workspace`) |
| Seal | `execute-process --seal-capsules` acotado a nombres tocados + witness según norma vigente |
| KA-TOR-01 | `binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true` |

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | Sonda `rev-parse` en `capsule_delivery_impact_assessment` no hereda stdout/stderr del padre (`Stdio::null` o `.output()`). | review diff L~1288 + helper |
| **AC-2** | Ningún otro `.status()` productivo en el camino DCC de `phase_capsules.rs` hereda stdout. | inventario post-fix (solo helper silencioso) |
| **AC-3** | Test `--lib` verifica `ref_spec` con `origin/<target>` presente y silencio estructural de stdio. | `sddia-qa run-cargo-test -- -p execute-process --lib <aut252>` |
| **AC-4** | Tras release acotado + seal: KA-TOR-01 verde (`binary_count == crate_count`, `stale_count: 0`, `missing_count: 0`, `success: true`). | salida sellado / tormenta |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | Helper silencioso; reemplazo `.status()` heredado; vacuna `aut252_*`; opcional `ref_spec` en early-return de `diff_name_only` Err |
| `docs/fixes/aut-252-dcc-stdout-sha-prefix-leak/` | `implementation.md` / `execution.md` / `validacion.md` en fases posteriores; `oracle-red.log` opcional Ola 0 |

## Fuera de alcance

- Migrar la sonda a `git-manager` / nuevos verbos de cápsula.
- Refactors amplios de `Command` en tests `#[cfg(test)]`.
- Cambiar semántica de impacto SddIA / prefijos `cumulo.paths`.
- Forja genómica / entity-manager / normas.
- Semillas `docs/todos/` desde Tekton/Argos.
- Editar `_agent_handoff.md` (runtime).

## Riesgos / no-regresión

- `Stdio::null()` vs `.output()`: ambos cierran la fuga; preferir null para no materializar el SHA en memoria.
- TempDir sin `git-manager`: early-return actual omite `ref_spec` → vacuna debe forzar inclusión o mock; no fingir verde sin assert de `ref_spec`.
- `SDDIA_LAB_SKIP_IMPACT_ASSESSMENT` en el entorno de test saltaría el handler: restaurar/ausentar la var (RAII).
- Anclas numéricas del refine pueden desplazar: buscar `rev-parse` / nombre de función.

## Dependencias

| Ítem | Relación |
|------|----------|
| `delivery-close-cycle` / fase «Impacto SddIA condicional» | dispara el handler |
| `invoke_git_manager` / `diff_name_only` | consumidor de `ref_spec` (ya silencioso) |
| Principio VII / `sddia-qa` | oráculo vacuna |
| KA-TOR-01 | paridad post-seal |

## Remisiones

| Ítem | Destino |
|------|---------|
| Handler | `phase_capsules.rs` L1264–1384 |
| Sonda (bug) | L1288–1293 `.status()` |
| Dispatch fase | ~L1733 `"Impacto SddIA condicional"` |
| PBI | AUT-252 / `PBI-CORE-DCC-STDOUT-SHA-PREFIX-LEAK` |
| Refine | `.SddIA/workspaces/refine-item/2658df9e-cb9c-42d6-a8f7-cb6b78a796f2/` |
| Oráculo test | `sddia-qa run-cargo-test -- -p execute-process --lib` |

## Nota blueprint

No se emite `plan.md`: reparación quirúrgica S (helper + stdio + vacuna + seal). Contrato Ola 0/1 y F1–F3 completo en este `spec.md`.
