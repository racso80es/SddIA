---
feature_name: aut-213-dcc-evol-auto-seal
created: "2026-12-09"
process: bug-fix
phase: design
branch_name: fix/aut-213-dcc-evol-auto-seal
persist_ref: docs/fixes/aut-213-dcc-evol-auto-seal
document_id: PBI-CORE-DCC-EVOL-AUTO-SEAL
tracker_ref: AUT-213
related:
  - AUT-188
  - AUT-198
  - AUT-203
  - AUT-204
execution_id: "dbc4baff-481d-4974-a719-b1e7e8a3bcf3"
priority: high
effort_est: S
value_class: FRICCION
refinement_seed: refined
---

# Spec — AUT-213 DCC evolution auto-seal

## Misión

Eliminar dos fricciones de cierre en `delivery-close-cycle` / `evolution-write`: (1) YAML inválido en `descripcion_breve` cuando el intent trae `"`, `\` o saltos de línea; (2) no-op de `Materializar evolution` sin `evolution_intent_file`, que deja material genómico bajo `SddIA/` sin registro commitado y provoca `EVOL_MATERIAL_UNREGISTERED` en la aduana.

## Fuentes consumidas

| Fuente | Estado |
|--------|--------|
| `objectives.md` | OK — `tracker_ref: AUT-213`, `document_id: PBI-CORE-DCC-EVOL-AUTO-SEAL` |
| Semilla orquestador + síntoma/repro/AC | OK — AC-1..AC-3 + evidencia locked |
| Código vivo | OK — `render_detail` L663–687; `capsule_evolution_write_before_digest` L637–742; `capsule_evolution_audit_gate` L812–859; `delivery_close` L242–283; `evolution_write::derive_descripcion` L73–83 / `run` L276–359; `delivery-close-cycle.md` § Materializar evolution |
| Issue Linear AUT-213 | No releído en esta sesión; anclado a semilla refinada + contraste de código |
| `plan.md` | **No emitido** — fix de cápsulas existentes; sin blueprint de proceso nuevo |

## Diagnóstico (causa raíz)

### Defecto A — YAML sin escape (`EVOL_RECORD_INVALID`)

| Pieza | Hecho |
|-------|--------|
| Origen texto | `derive_descripcion` concatena `title` + `motive` sin sanitizar (`evolution_write.rs` L73–83). |
| Render | `render_detail` interpola `{desc}` crudo en `descripcion_breve: "{desc}"` (L680, L684). |
| Escape parcial | `relacionado` sí escapa `"` vía `replace('"', "\\\"")` (L674); `desc` **no**. |
| Fallo | Comillas, backslashes o newlines rompen el escalar YAML → registro no canónico → `EVOL_RECORD_INVALID` (`REASON_INVALID`, L11). |

Cadena:

```text
intent.title/motive con " | \ | \n
  → derive_descripcion → descripcion_breve cruda
  → render_detail format!(descripcion_breve: "{desc}")
  → YAML frontmatter inválido → validate_canonical / parse → EVOL_RECORD_INVALID
```

### Defecto B — Materializar evolution es no-op sin intent (`EVOL_MATERIAL_UNREGISTERED`)

| Pieza | Hecho |
|-------|--------|
| Contrato proceso | `delivery-close-cycle` exige materializar vía `sddia-qa evolution-write` + commit `skill:git-manager` **antes** de Aduana y sello `diff_digest` (MAN-58; proceso L33–35 / nota L136). |
| Handler vivo | `capsule_evolution_write_before_digest` solo invoca `evolution-write` si hay `evolution_intent_file` (inputs) o `state.evolution_intent_path` (L654–706). |
| Sin intent | No escribe; status `executed`, `wrote: false`, mensaje «Sin intent no se bloquea» (L736–741). **No** auto-sintetiza intent. **No** commitea `SddIA/evolution/`. |
| Gate posterior | `capsule_evolution_audit_gate` sigue fail-closed (`gate-evolution --json --range --sync-base`, L630–632 / L812–859). Con material genómico no cubierto → `EVOL_MATERIAL_UNREGISTERED`. |
| Rama «Aduana» | `capsule_evolution_materialize` en fase Aduana también es no-op sin `inputs.evolution_intent` (L756–758); no sustituye el prerrequisito de Materializar. |
| Check residual | Bloqueo por `EVOL_MATERIAL_UNREGISTERED` **previo** en state (L708–734) solo ayuda en reintento con gate ya poblado; en ciclo corto fresco no materializa. |

Cadena:

```text
DCC + diff material SddIA/ sin evolution-write manual
  → Materializar evolution: sin intent_file → no-op (wrote=false)
  → (sin commit SddIA/evolution/)
  → Aduana evolution: gate-evolution --range --sync-base
  → EVOL_MATERIAL_UNREGISTERED → ciclo bloqueado
```

## Directrices (D1–D5)

| ID | Decisión |
|----|----------|
| **D1** | Escapar `descripcion_breve` (y el mismo `desc` usado en el template) como escalar YAML entre comillas dobles: `"`, `\`, `\n`/`\r`, y demás escapes YAML 1.1 de double-quoted. Preferir helper local `yaml_escape_double_quoted` (o serialización equivalente) **antes** del `format!`; no depender de «sanitizar» title/motive en el intent. |
| **D2** | `# {desc}` del cuerpo Markdown: usar la descripción **sin** escapes YAML (texto humano); el fallo canónico es el frontmatter. Si el H1 con newlines degrada legibilidad, truncar a primera línea **solo** en el H1 — opcional, no gate AC-1. |
| **D3** | `capsule_evolution_write_before_digest` auto-materializa cuando **no** hay intent explícito **y** existe diff material bajo `SddIA/` aún no cubierto (misma semántica L-EXCL/L-SELF que `derive_relacionado`): sintetiza envelope `sddia.evolution.intent` 1.0.0 desde contexto DCC (`branch_name`, `persist_ref`, `source_process`, `tracker_ref` si existe), invoca `sddia-qa evolution-write --json` (stdin o request-file temporal), y si escribió registro nuevo → `invoke_git_manager(commit)` **acotado** a paths bajo `SddIA/evolution/` (detalle + `Evolution_log.md`). |
| **D4** | No-op explícito si: lab `SDDIA_LAB_SKIP_EVOLUTION_WRITE`; sin material genómico; `evolution-write` responde skipped/idempotent; o ya hay cobertura. Intent explícito (`evolution_intent_file` / path en state) conserva precedencia sobre el sintético. |
| **D5** | `capsule_evolution_audit_gate` **sin** relajar cobertura ni `hash_integrity`. Prohibido omitir `--range`/`--sync-base`, fail-open, o saltar la aduana tras auto-seal. |

## Solución

### L1 — Escape YAML en `render_detail` (AC-1)

En `SddIA/skills/sddia-evolution-register/src/lib.rs`:

1. Añadir `yaml_escape_double_quoted(s: &str) -> String` (mínimo: `\\`, `\"`, `\n`, `\r`, `\t`; resto printable seguro en double-quoted).
2. En `render_detail`, sustituir interpolación cruda: `descripcion_breve: "{esc}"` con `esc = yaml_escape_double_quoted(desc)`.
3. Vacunas `--lib` en el crate del skill:

| ID | Estímulo `desc` | Expectativa |
|----|-----------------|-------------|
| **T-YAML-1** | contiene `"` | frontmatter parseable; `descripcion_breve` redonda al original; sin `EVOL_RECORD_INVALID` |
| **T-YAML-2** | contiene `\` | idem |
| **T-YAML-3** | contiene salto de línea | idem |
| **T-YAML-4** | mezcla `"` + `\` + `\n` + carácter especial YAML (`:`, `#`) | idem + `validate_canonical` no emite `EVOL_RECORD_INVALID` por parse |

Oráculo:

```text
sddia-qa run-cargo-test -- -p sddia-evolution-register --lib <filtro render_detail|yaml_escape>
→ 0 fallos
```

### L2 — Auto-materializar + commit acotado (AC-2)

En `capsule_evolution_write_before_digest` (`phase_capsules.rs`):

```text
si SDDIA_LAB_SKIP_EVOLUTION_WRITE → skipped (inalterado)

intent_path = evolution_intent_file | state.evolution_intent_path
si intent_path → evolution-write --request-file (camino actual)
si no:
  si source_process ∉ {feature, bug-fix, refactorization} → no-op executed
  sintetizar intent sddia.evolution.intent:
    title ← branch_name | persist_ref | "delivery-close-cycle"
    motive ← "auto-seal DCC: material SddIA/ sin registro cubierto"
    impact_summary ← tracker_ref | persist_ref | "genomic material"
    change_type ← "modificacion"
  evolution-write --json (stdin)

si success && escribió registro nuevo (no skipped/idempotent):
  invoke_git_manager(commit, {
    message: "delivery-close: materializar evolution",
    files: [<paths bajo SddIA/evolution/ tocados>]  // SOLO evolution/
  })
  wrote = true
si skipped / sin material / idempotent:
  wrote = false; status executed; no-op
si evolution-write o commit fallan:
  status blocked; friction F-DCC-EVOLUTION-WRITE-REQUIRED (o dedicada commit)
```

Notas de implementación:

- Reutilizar resolución `resolve_sddia_qa_bin` y patrón de commit de sello diff (`delivery_close.rs` L623–629) vía `invoke_git_manager`; **prohibido** `git commit` raw.
- Detección de «hay que escribir»: preferir resultado de `evolution-write` (skipped `L-SELF` / idempotent → no-op) sobre un segundo gate previo; evita duplicar lógica de cobertura.
- Intent sintético: campos semánticos únicamente (veto UUID/`relacionado`/`hash_integrity` en data — contrato `EvolutionIntentDto`).
- Tras write+commit, la fase Aduana sigue siendo el oráculo de cobertura.

Vacunas `--lib` (`execute-process`):

| ID | Estímulo | Expectativa |
|----|----------|-------------|
| **T-AUTO-1** | repo lab con path material `SddIA/**` no cubierto, sin `evolution_intent_file` | `evolution-write` invocado; `wrote: true`; commit solo bajo `SddIA/evolution/` |
| **T-AUTO-2** | sin paths materiales `SddIA/` (o solo evolution self) | no-op; sin commit; status executed |
| **T-AUTO-3** | intent_file explícito presente | usa request-file; no sustituye por sintético |
| **T-AUTO-4** | `SDDIA_LAB_SKIP_EVOLUTION_WRITE=1` | skipped |

Oráculo:

```text
sddia-qa run-cargo-test -- -p execute-process --lib <filtro evolution_write_before|auto_seal|materializar>
→ 0 fallos
```

### L3 — Aduana fail-closed intacta (AC-3)

- No modificar predicados de éxito/bloqueo de `capsule_evolution_audit_gate`.
- Conservar `evolution_gate_args() == ["gate-evolution", "--json", "--range", "--sync-base"]`.
- Test de no-regresión existente (p. ej. bloqueo `EVOL_MATERIAL_UNREGISTERED` L2586–2600) sigue verde; añadir assert de que auto-seal **previo** no altera args del gate.

### L4 — Higiene

- `sddia-qa verify-compiled-capsules --json` → `success: true`, `stale_count: 0` tras rebuild de skill/tool tocados.
- Documentación proceso: si el cuerpo de `delivery-close-cycle.md` § Materializar ya describe auto-materialización, alinear una frase a «sintetiza intent si ausente»; **sin** inventar `hash_signature` a mano (recalc vía `sddia-qa` si el frontmatter de fases cambia — preferir no tocar fases YAML).

## Criterios de aceptación

| ID | Criterio | Oráculo |
|----|----------|---------|
| **AC-1** | `render_detail` escapa `descripcion_breve`; intents con `"`, `\`, newlines y especiales YAML pasan canonicidad sin `EVOL_RECORD_INVALID`. | Review L663–687 + T-YAML-1..4 |
| **AC-2** | `capsule_evolution_write_before_digest` auto-materializa + commit acotado a `SddIA/evolution/` ante material no cubierto; no-op si cobierto / sin material / lab skip. | Review L637–742 + T-AUTO-1..4 |
| **AC-3** | Aduana `gate-evolution --json --range --sync-base` permanece fail-closed (cobertura + `hash_integrity`). | Review L812–859 + test gate no-regresión |

## Superficies (Tekton)

| Archivo | Cambio |
|---------|--------|
| `SddIA/skills/sddia-evolution-register/src/lib.rs` | L1: escape YAML + tests T-YAML-* |
| `SddIA/engine/execute-process/src/engine/phase_capsules.rs` | L2: auto-intent + evolution-write + commit evolution/; tests T-AUTO-* |
| `SddIA/engine/execute-process/src/engine/delivery_close.rs` | Solo si el cableado de fase o helpers de commit/intent lo exigen; sin relajar Aduana |
| `SddIA/tools/sddia-qa/src/evolution_write.rs` | **Sin cambio semántico requerido** (`derive_descripcion` puede seguir crudo; el escape es en register). Touch solo si hace falta API de prueba compartida |
| `SddIA/library/codexes/codex-software-engineering/process/delivery-close-cycle.md` | Ajuste documental mínimo de nota MAN-58 si el texto contradice auto-seal (sin mutar `phases` si no es necesario) |

## Fuera de alcance

- Relajar o omitir `capsule_evolution_audit_gate` / `hash_integrity`.
- Redacción manual de UUID, `relacionado` o `hash_integrity` en registros nuevos.
- Auto-seal fuera de `delivery-close-cycle` (hooks pre-push, PPR) salvo reutilizar la misma cápsula ya cableada.
- Semillas `docs/todos/` (solo Cumulo / `Kaizen_Alert_Required`).
- Reabrir AUT-188 / AUT-198 / AUT-203 / AUT-204 más allá del correlato de fricción evolution.

## Riesgos / no-regresión

- Intent sintético con caracteres especiales en `branch_name`/`persist_ref` → depende de AC-1; orden de merge en la misma rama: L1 antes o junto a L2.
- Commit demasiado amplio: **veto** a stagear fuera de `SddIA/evolution/`.
- Doble materialización: intent_file + sintético — D4 da precedencia al explícito.
- `capsule_evolution_materialize` en Aduana permanece no-op sin `evolution_intent`; no debe convertirse en segundo writer silencioso que compita con Materializar.

## Dependencias

- MAN-58 / `sddia-evolution-sync` — única vía `evolution-write` + intent semántico.
- AUT-198 — síntoma empírico `EVOL_MATERIAL_UNREGISTERED` en cierre con material genómico (related; no reabrir alcance DLT).
- Contrato `sddia.evolution.intent` 1.0.0 / `EvolutionIntentDto`.

## Evidencia locked

`delivery_close.rs` L242–283; `phase_capsules.rs` L637–742, L745–810, L812–859, L630–632; `sddia-evolution-register/src/lib.rs` L11, L277–341, L663–687; `evolution_write.rs` L73–83, L177–202, L242–274, L276–359; `delivery-close-cycle.md` L33–40, L136–137; `EVOL_RECORD_INVALID`; `EVOL_MATERIAL_UNREGISTERED`; `render_detail`; `derive_descripcion`; `derive_relacionado`; `persist_atomic`; `validate_canonical`; `capsule_evolution_write_before_digest`; `capsule_evolution_audit_gate`; `hash_integrity`; `evolution_intent_file`.
