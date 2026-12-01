---
feature_name: man-58-evolution-write-determinista
created: "2026-12-01"
process: feature
branch_name: feat/man-58-evolution-write-determinista
persist_ref: docs/features/man-58-evolution-write-determinista
tracker_ref: MAN-58
document_id: PBI-EVOLUTION-WRITE-DETERMINISTA
execution_id: "69300554-bc05-4bd7-afa9-ed1f71533489"
---

# Objetivos — man-58-evolution-write-determinista

## Misión

Delegar toda la mecánica física de registros bajo `SddIA/evolution/` a un generador determinista en Rust (`evolution-write`) alimentado solo por un DTO semántico (`EvolutionIntentDto` / `sddia.evolution.intent/1.0`), eliminando fallos `EVOL_RECORD_INVALID`, `EVOL_MATERIAL_UNREGISTERED`, `EVOL_HASH_MISMATCH` y el bucle de resello de `diff_digest` causados por redacción manual de agentes.

## Alcance

- Contrato `sddia.evolution.intent/1.0` en `SddIA/contracts/` + `struct` Rust `EvolutionIntentDto` (`title`, `motive`, `impact_summary`, `change_type`).
- Subcomando/cápsula `evolution-write` (vía `sddia-qa` / `execute-process`) que, atómicamente: UUID v4, `relacionado` desde `git diff origin/main...HEAD` (filtros L-EXCL/material), `hash_integrity` SSOT, escritura `SddIA/evolution/<uuid>.md`, update de `Evolution_log.md`.
- Orden en `delivery-close-cycle`: materializar evolution **antes** del `diff_digest` final en `validacion.md`.
- Actualizar prompts/contratos de proceso que aún mandan redactar evolution a mano (vía `entity-manager` cuando toque genoma indexado).

### Fuera de alcance

- Redacción manual por agentes de frontmatter, UUID v4, `relacionado` o `hash_integrity`.
- Migración histórica del universo `SddIA/evolution/`.
- Reabrir MAN-57 / Imprenta base.
- Cambiar reason-codes o semántica de `gate-evolution`.

## Criterios de aceptación

- **AC-1 (`K-INTENT`):** Existe schema versionado `sddia.evolution.intent/1.0` bajo `SddIA/contracts/` con paridad 1:1 respecto a `EvolutionIntentDto`; campos mecánicos ausentes del DTO.
  - **Oráculo:** `sddia-qa verify-contracts-parity --json` incluye el schema de intent; test de deserialización rechaza payload con `hash_integrity`/`relacionado`/`id_cambio` inyectados como campos de intent.
- **AC-2 (`K-WRITE`):** `evolution-write` materializa registro canónico v1.1.2 + fila de índice de forma atómica a partir de un intent válido.
  - **Oráculo:** test/integración: intent válido → fichero `SddIA/evolution/<uuid-v4>.md` + fila en `Evolution_log.md`; intent inválido → `success: false` y **cero** mutación en disco.
- **AC-3 (`K-REL`):** Ante un diff con ≥2 paths materiales fuera de `directories.evolution/**`, `relacionado` contiene el 100 % de esas rutas y `gate-evolution` pasa a la primera.
  - **Oráculo:** fixture de diff multi-path + `sddia-qa gate-evolution --json --range` → `EVOL_OK`; aserción de cobertura de `relacionado`.
- **AC-4 (`K-ORDER`):** En `delivery-close-cycle`, el registro evolution queda materializado/commiteado antes del sellado final de `diff_digest` en `validacion.md` (sin commit extra de resello por el propio registro).
  - **Oráculo:** test de secuencia del ciclo / smoke documentado: orden evolution → digest; ausencia de segundo ajuste de `diff_digest` motivado solo por el alta evolution.
- **AC-5 (`K-PROMPT`):** Contratos/prompts de proceso dejan de instruir escritura manual de mecánicos evolution; apuntan a `evolution-write`.
  - **Oráculo:** gate/búsqueda determinista en el corpus de prompts/contratos tocados (sin literales de instrucción «redacta hash_integrity/relacionado/UUID a mano»); diff de genoma vía `entity-manager` cuando aplique.

## Ley aplicada

- Git exclusivamente vía `skill:git-manager`.
- Documentación de fase: un `.md` por acción con frontmatter (`features-documentation-pattern`).
- Materialización de artefactos del piloto solo vía MCP `sddia-workspace-server`.
- Genoma indexado solo vía `entity-manager` / creators (DA-2).
- Oráculo mecánico en rojo en Ola 0 antes de cambios productivos (`KZ-PRM-01`).
- Jerarquía: Acción → Agente → Skill → Tools.
