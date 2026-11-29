---
capabilities:
- file-read
- file-write
- list-directory
- delete-file
- create-directory
- move-file
- patch-file
context: filesystem-ops
contract: skills-contract v1.1.0
hash_signature: sha256:52407afeadada301f2013841f0ac14147b9d47e58bfa6025771f7bbfc113bda9
inputs:
- operation: 'Enum estricto: [READ_FILE, WRITE_FILE, LIST_DIR, DELETE_FILE, CREATE_DIR, MOVE_FILE, PATCH_FILE]'
- target_path: Ruta relativa al directorio raíz del workspace (workspace_root o SDDIA_WORKSPACE_ROOT)
- content: (Opcional) Cadena para WRITE_FILE o diff unificado para PATCH_FILE
- destination_path: (Opcional) Ruta de destino para MOVE_FILE
- workspace_root: '(Opcional) Raíz absoluta del proyecto; default: SDDIA_WORKSPACE_ROOT o repo Core'
name: filesystem-manager
outputs:
- exitCode: 0 para éxito, 1 para error
- data: Contenido del archivo (READ_FILE) o array de strings (LIST_DIR)
- error_log: Descripción detallada si exitCode es 1
provides:
- contract: doc.closure
  id: doc:closure
  version: 1.0.0
- contract: fs.persist
  id: fs:persist
  version: 1.0.0
source_sha256: sha256:57d6002775a6f868be310163d4071817eecce3cb23a040f00eec99bec7d3187e
uuid: 55068db1-128e-4385-9b66-84b47f34d8f2
version: 2.0.0
---

# Skill: Filesystem Manager (cápsula física)

## Propósito
Interfaz física con el disco bajo `workspace_root`, sin depender del IDE. Operaciones acotadas por Cerbero (`filesystem-ops`).

## Interfaz de entrada y salida
Cápsula nativa **`filesystem-manager`**: `SddIA/target/{debug,release}/filesystem-manager`. JSON por stdin; respuesta JSON en stdout (`success`, `exitCode`, `data`).

Invocación: `./sddia-run.sh` con DI hacia `skill:filesystem-manager`.

Implementación: `SddIA/skills/filesystem-manager/`.

## 3. Límites
- Path traversal (`..`, rutas absolutas fuera de raíz) → `PROJECT_SCOPE_ESCAPE`.
- `PATCH_FILE`: diff unificado; hunk que no casa → exit 1, fichero intacto.

## 4. Referencias
- `SddIA/norms/skill-io-filesystem-manager-frozen.md`
- `SddIA/skills/skills-contract.md`
