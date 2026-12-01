# Norma — Sincronismo y trazabilidad SddIA (evolution)

**Ámbito:** cambios en artefactos bajo `./SddIA/` (normas, procesos, acciones, agentes, skills definición, tokens, etc.), salvo que la herramienta de validación excluya rutas puntuales (p. ej. detalles en `directories.evolution` según versión del binario).

**Fuente de rutas:** claves del contrato Cúmulo (`SddIA/core/cumulo.paths.json` fusionado con `.SddIA/local.paths.json`). No usar rutas literales en documentación normativa.

## 1. Obligación de registro

Toda **alta**, **baja** o **modificación** material bajo `./SddIA/` debe quedar reflejada en el protocolo evolution **en la misma intervención o en el mismo PR**:

1. Fichero de detalle `{id_cambio}.md` con frontmatter conforme a `normative_documents.evolution_contract` (contrato v1.1).
2. Entrada correspondiente en el índice `normative_documents.evolution_log`.

**Identificador:** `id_cambio` = **UUID v4**; nombre de fichero = `{id_cambio}.md`.

**Tipología (`tipo_operacion`):**

| Valor | Uso mínimo |
| :--- | :--- |
| `alta` | Nuevo artefacto o entidad normativa. |
| `baja` | Eliminación o retirada documentada; incluir `rutas_eliminadas` y `commit_referencia_previo` cuando aplique. |
| `modificacion` | Cambio de contenido sin alta/baja estructural clara. |

## 2. Separación respecto a evolución de producto

- **`directories.evolution`** — protocolo de trazabilidad del **ecosistema SddIA** en este repositorio.
- **`paths.evolutionPath`** / `docs/evolution/` — evolución de **producto** (features, cierres). No son intercambiables.

## 3. Implementación

- **Única vía de materialización nueva (MAN-58):** `sddia-qa evolution-write` con envelope intent JSON schema `sddia.evolution.intent` (datos semánticos: título, motivo, impacto, `change_type`). El host deriva mecánicamente UUID v4, `relacionado` (diff material L-EXCL/L-SELF) y `hash_integrity`. **Veto** a redacción manual de `hash_integrity`, `relacionado` o UUID en registros nuevos.
- **Capa interna orquestada:** `evolution-register` (cápsula WASI / `sddia-qa evolution-register`) permanece como motor de cálculo/verdict/rehash invocado por el host; no es la superficie operativa preferente para materializar altas nuevas.
- **Registro y validación:** binarios Rust publicados en `paths.skillsRustPath`, cápsula `paths.skillCapsules.sddia-evolution-register`, contrato JSON alineado a `SddIA/skills/skills-contract.json` (sin `.ps1` como entrega principal).
- **Watcher local:** aviso ante cambios bajo `./SddIA/`; no sustituye el registro con metadatos completos.
- **CI:** validación en PRs que alteren `./SddIA/` (ver workflow de repositorio).

## 4. Cumplimiento en agentes e IDE

Los agentes y editores (Cursor, Jules, etc.) deben asumir esta norma como **innegociable**. La difusión en `.cursor/rules` es refuerzo; la **fuente canónica** es esta norma + contrato + CI.

## 5. Referencias

- Contrato: `normative_documents.evolution_contract`.
- Cúmulo: `SddIA/core/cumulo.paths.json` + `.SddIA/local.paths.json`.
- Touchpoints IA: `SddIA/norms/touchpoints-ia.md`.
