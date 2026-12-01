---
contract_version: "1.3.0"
entity_type: "agent"
jurisdiction: "Core SddIA"
---

# Contrato de Agentes (S+ Grade)

Este documento rige la estructura, obligaciones y límites operativos de cualquier Agente (entidad de dominio) que opere dentro del ecosistema SddIA. Ningún agente podrá ser instanciado o reconocido por Cúmulo si viola las siguientes cláusulas.

## 1. Identidad Atómica (Innegociable)
Todo agente debe poseer un documento de definición (`{name}.md`) que declare obligatoriamente:
* **`uuid`**: Identificador único universal (v4). Inmutable a lo largo de la vida del agente.
* **`name`**: Nombre con aporte de contexto sobre la entidad.
* **`version`**: Control de versiones semántico (SemVer).
* **`contract`**: Versión de contrato implementado.
* **`allowed_policies`**:` Array innegociable de Contextos de Ejecución a los que el agente tiene acceso.
* **`inputs` / `outputs`**: Definición estandarizada de la interfaz de comunicación.
* **`hash_signature`**: (Opcional en desarrollo, obligatorio en producción) Firma criptográfica que valida la integridad de sus instrucciones base.

## 2. Consciencia Espacial (Obediencia al SSOT)
Queda estrictamente prohibido que un agente posea rutas locales o "hardcodeadas" hacia archivos del ecosistema. 
* Todo agente está obligado a leer su topología desde el mapa maestro: `cumulo.paths.json`.
* Cualquier interacción con otras entidades de dominio SddIA debe extraerse primero de las rutas definidas por Cúmulo. La alucinación de rutas se considera un fallo de integridad letal.

## 3. Interfaz de Interacción
La comunicación con el agente debe ser estandarizada. Todo agente debe declarar en su definición:
* **`inputs`**: Estructura de datos requerida para iniciar su ciclo de pensamiento.
* **`outputs`**: Artefactos esperados tras su ejecución (ej. un archivo Markdown, un JSON, un comando de terminal delegado a un skill).

## 4. Física del Valor y Evolución (Bloque Latente)
Para facilitar el Desarrollo Kaizen y la futura industrialización, el esquema del agente permite (de forma opcional en la Fase Core) la inclusión de métricas de termodinámica operativa:
* `minteo_maximo`: Límite de instancias o usos permitidos antes de requerir evolución.
* `porcentaje_de_exito`: Variable actualizable que audita la eficacia histórica del agente en sus tareas.

## 5. Perfil cognitivo y tipo de pensamiento (`llm_profile`, obligatorio en Core v1.3.0)
El genoma declara un perfil de pensamiento abstracto (`thinking_profile`); la instancia local (`.SddIA/llm-runtime.local.json` o bóveda `.SddIA/.dev/.env`) resuelve el proveedor activo y el modelo físico sin acoplar el genoma. Prohibido incrustar slugs comerciales de modelos, IPs o URLs de inferencia en `SddIA/`.

```yaml
llm_profile:
  thinking_profile: "reasoning" # reasoning | audit | execution | deterministic
  tier: "high"                  # high | medium | low | none (alias retrocompatible v1)
  description: "texto breve de la carga cognitiva"
```

* **Taxonomía cerrada (`thinking_profile`):**
  * `reasoning` (`tier: high`): análisis profundo, mayéutica, diseño arquitectónico y especificación (`mayeuta`, `dedalo`).
  * `audit` (`tier: medium`): síntesis determinista de evidencias y juicio de artefactos (`argos`).
  * `execution` (`tier: low`): forja táctica acotada a especificación (`tekton`).
  * `deterministic` (`tier: none`): lógica determinista sin LLM (`cerbero`, `cumulo`, `radamanto`). Una fase cuyos delegados son solo `deterministic` **no** invoca proveedor LLM.
* **Precedencia en fases multi-agente:** `reasoning > audit > execution > deterministic`.

## 6. Descriptor de rol cognitivo (`cognitive_role_descriptor`, opcional)

Campo YAML opcional. Una línea, vocabulario industrial. No sustituye a `llm_profile`.

```yaml
cognitive_role_descriptor: "una línea, vocabulario industrial"
```

El catálogo de `agents/index.md` reproduce el descriptor en la columna **Cognitive role**. La Aiúa no es una fila de ese catálogo.

## 7. Punteros JSON Schema (Ola 0 / MAN-57)

* **input_schema:** `SddIA/contracts/sddia.envelope.schema.json`
* **output_schema:** `SddIA/contracts/imprenta.artifact.schema.json`