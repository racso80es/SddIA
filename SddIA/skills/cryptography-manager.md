---
capabilities:
- sha256-generation
- hash-validation
- uuid-generation
context: quality-assurance
contract: skills-contract v1.1.0
hash_signature: sha256:51bd92cda57dac0c2f44c0b3bd80016f342bfebbe56f7aabf1077906ba7d95be
inputs:
- operation: 'Enum: [GENERATE_SHA256, VALIDATE_HASH, GENERATE_UUID]'
- target_type: 'Enum: [STRING, FILE_PATH]; omitido o ignorado cuando operation es GENERATE_UUID'
- target_payload: 'STRING: cadena a hashear (GENERATE_SHA256+STRING) o ruta relativa al workspace (GENERATE_SHA256+FILE_PATH). VALIDATE_HASH: objeto JSON {"expected_sha256":"<hex64>","subject":"..."} si target_type es STRING, o {"expected_sha256":"<hex64>","path":"..."} si es FILE_PATH. GENERATE_UUID: null o cadena vacía.'
name: cryptography-manager
outputs:
- success: boolean
- exitCode: 0 éxito, 1 error
- data: 'objeto con `result`: digest hex64 (GENERATE_SHA256), boolean (VALIDATE_HASH) o UUID v4 en minúsculas (GENERATE_UUID)'
- error: cadena de diagnóstico si success es false
source_sha256: sha256:c76576defced57287d53a0e0191d24217d365c97e3ba52ae4784bf5ba7629e1d
uuid: f2fb2857-39cf-4d40-b8b9-8e99f1caa7d0
version: 1.0.0
---

# Skill: cryptography-manager (cápsula física)

## 1. Propósito y Naturaleza
`cryptography-manager` centraliza operaciones criptográficas deterministas (SHA-256, validación de hash, UUID v4) para eliminar cálculos mentales de la IA y garantizar bytes exactos en auditorías de calidad.

## 2. Motor de ejecución (no LLM-Native)
Esta skill **no** es LLM-Native. Su uso requiere invocar la cápsula homónima resuelta vía `cumulo.paths.json` → `compiled_capsules` → `SddIA/target/{release|debug}/cryptography-manager` (preferente WASM en `compiled_capsules.wasm_root`), pasando **un único objeto JSON por stdin** y leyendo **exclusivamente** la respuesta JSON de stdout.

Invocación orientativa: `./sddia-run.sh --tool cryptography-manager`

Invocación directa (tras `cargo build -p cryptography-manager`): `SddIA/target/debug/cryptography-manager`

Implementación: crate Rust `SddIA/skills/cryptography-manager/`.

## 3. Contrato I/O (stdin / stdout)
* **Entrada:** JSON UTF-8 con `operation`, `target_type` (salvo `GENERATE_UUID`) y `target_payload` según el esquema del frontmatter.
* **Salida:** JSON con `success`, `exitCode`, y `data.result` en éxito; o `error` en fallo. El proceso debe terminar con código de salida igual a `exitCode`.

## 4. Límites termodinámicos
* Rutas `FILE_PATH` deben ser **relativas** al directorio de trabajo actual; rutas absolutas y escapes fuera del workspace (`..`) se rechazan con `exitCode: 1`.
* `expected_sha256` en `VALIDATE_HASH` debe ser hex minúsculas o mayúsculas de longitud 64; la comparación es contra el digest calculado en minúsculas.
