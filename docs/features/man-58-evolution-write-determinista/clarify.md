---
feature_name: man-58-evolution-write-determinista
created: "2026-12-01"
process: feature
purpose: Estabilización de decisiones D-E1..D-E8 para generación y sellado determinista de registros SddIA/evolution vía evolution-write
branch_name: feat/man-58-evolution-write-determinista
persist_ref: docs/features/man-58-evolution-write-determinista
tracker_ref: MAN-58
document_id: PBI-EVOLUTION-WRITE-DETERMINISTA
execution_id: "69300554-bc05-4bd7-afa9-ed1f71533489"
status: clarificado
---

# Clarificación — man-58-evolution-write-determinista

## Origen y refinamiento

- Semilla: `PBI-EVOLUTION-WRITE-DETERMINISTA` / tracker `MAN-58`.
- Refine previo: `.SddIA/workspaces/refine-item/d6f69069-6471-4307-a75d-718897ebaa61/` (`verdict: refined`, `open_questions: []`).
- Fricción a cerrar: agentes LLM redactan a mano frontmatter / UUID v4 / `relacionado` / `hash_integrity` bajo `SddIA/evolution/` → `EVOL_RECORD_INVALID`, `EVOL_MATERIAL_UNREGISTERED`, `EVOL_HASH_MISMATCH` y bucles de resello de `diff_digest` en `validacion.md`.
- Dependencia: `PBI-SDDIA-CONTRACTS-IMPRENTA` / `MAN-57` (Ola 0 Imprenta + `SddIA/contracts/`). Evidencia documental: `docs/features/man-57-sddia-contracts-imprenta/validacion.md` con `global: APTO` en su rama; esta feature **consume** ese cimiento, no lo reabre.
- Contrato vigente de registros: `SddIA/evolution/evolution_contract.md` v1.1.2. Cápsula existente de cotejo/alta: `sddia-evolution-register` (verdict/alta/rehash). El gap es la **entrada semántica mínima** y la **derivación mecánica automática**, no reinventar `canonical_hash`.

## Decisiones estabilizadas (`D-E1` .. `D-E8`)

- **D-E1 (contrato de intención):** Se versiona `sddia.evolution.intent/1.0` bajo `SddIA/contracts/` con DTO Rust `EvolutionIntentDto` de campos **solo semánticos**: `title`, `motive`, `impact_summary`, `change_type`. Prohibido incluir en el DTO: UUID, `relacionado`, `hash_integrity`, fecha inventada o rutas de filename.
- **D-E2 (mapeo tipológico):** `change_type` del intent se proyecta al enum canónico `tipo_operacion` ∈ {`alta`, `baja`, `modificacion`} de `evolution_contract` v1.1.2. Si el intent aporta un alias legacy (`feature`, `bug-fix`, `refactorizacion`, …), se aplica la misma tipología legacy→canónica del contrato (§3). Valores fuera de ese mapa → rechazo de contrato **antes** de escribir.
- **D-E3 (cápsula `evolution-write`):** Subcomando/cápsula determinista integrado en `sddia-qa` / cadena `execute-process` que recibe JSON `EvolutionIntentDto` (envelope tipado vía capa MAN-57) y ejecuta **atómicamente**:
  1. UUID v4 → `id_cambio` = stem de `SddIA/evolution/<uuid>.md`.
  2. `relacionado` exhaustivo desde `git diff origin/main...HEAD`, excluyendo no-materiales / volátiles y el propio árbol `directories.evolution/**` (L-EXCL / L-SELF del contrato; sin listas ad hoc en hooks).
  3. Cuerpo canónico + `hash_integrity` vía algoritmo SSOT de `sddia-evolution-register` (`canonical_hash`); serialización YAML con `serde_yaml` / Imprenta — **cero** YAML a mano por LLM.
  4. Upsert determinista de la fila en `SddIA/evolution/Evolution_log.md`.
  Fallo en cualquier paso → `success: false`, **cero** escrituras parciales (detalle sin índice o viceversa ⇒ `EVOL_ATOMICITY`).
- **D-E4 (reuso, no fork del algoritmo):** `evolution-write` **orquesta** la cápsula/CLI ya existentes (`evolution-register` / `evolution-rehash` / persistencia host de `sddia-qa`). Prohibido un segundo algoritmo de hash o un segundo esquema de filename. Prohibido que el LLM calcule `sha256sum`/Python/`openssl` ad hoc.
- **D-E5 (veto de redacción manual):** Tras merge de esta feature, ningún agente ni prompt de proceso instruye redactar/editar a mano frontmatter, UUID v4, `relacionado` o `hash_integrity` de `SddIA/evolution/*.md`. La única vía autorizada de materialización nueva es `evolution-write` (o mutaciones host ya gobernadas por `sddia-qa` que ella invoque).
- **D-E6 (orden en `delivery-close-cycle`):** En el flujo de cierre, la materialización/commit del registro evolution ocurre **antes** del cálculo final de `diff_digest` en `validacion.md`. Objetivo: eliminar el bucle de resello posterior cuando el registro entra en el diff sellado.
- **D-E7 (prompts/contratos de proceso):** Se actualizan los contratos/prompts/codexes que hoy mandan al LLM «escribir evolution a mano» para apuntar a `evolution-write` + intent JSON. Mutaciones de genoma indexado (`SddIA/process/`, `SddIA/agents/`, …) pasan por `entity-manager` (DA-2); no forja directa IDE.
- **D-E8 (fuera de alcance sellado):**
  - Migración/reescritura del universo histórico de `SddIA/evolution/` (ya cubierto por `evolution-history-normalization`).
  - Reabrir alcance de MAN-57 (Imprenta/envelope/paridad de schemas base).
  - Sustituir `gate-evolution` ni cambiar reason-codes existentes.
  - Autorizar a agentes a completar mecánicos «si falla la cápsula».

## Asunciones de trabajo

- `git diff origin/main...HEAD` es el universo de correlación material del cierre en rama feature; untracked y `compiled_capsules` no entran (contrato §7).
- `fecha` la aporta el host/cápsula en el momento de escritura (ISO/`YYYY-MM-DD`); el intent **no** la inventa ni la exige al LLM.
- `descripcion_breve` / impacto narrativo se derivan de `title` / `motive` / `impact_summary` del intent sin que el agente toque el frontmatter.
- Si MAN-57 aún no está mergeado en `main` al iniciar Ola 1, esta feature se implementa **sobre** la superficie de contratos/Imprenta ya APTO en su rama, o espera el merge; no reimplementa `sddia-io`/`sddia-artifacts`.

## Preguntas abiertas

- Ninguna bloqueante para pasar a `spec.md`. Detalle de nombre exacto del subcomando CLI (`sddia-qa evolution-write` vs. binario dedicado) y del schema file (`sddia.evolution.intent.schema.json`) se fija en `spec.md` sin reabrir D-E1..D-E8.

## Bloqueadores

- Ninguno documental. Dependencia técnica: superficie MAN-57 (contracts + serialización YAML determinista) disponible para el envelope/DTO; no hay preguntas abiertas del refine.
