---
id: lancedb-atoms-repo
uuid: "b8f4e2a1-9c3d-4f71-a205-6e1d9c0b4a72"
type: infrastructure-adapter
version: "1.0.0"
status: active
crate_name: sddia-infrastructure-lancedb-atoms
impl_dir: lancedb_atoms_repo
contract: "adapters-contract v1.0.0"
port: "CognitiveMemoryPort"
context: cognitive-memory
---

# Adaptador: lancedb-atoms-repo

Implementación host del puerto `CognitiveMemoryPort` sobre tabla LanceDB `memory_atoms`.

## Estado

**Active.** Tabla `memory_atoms` en URI `paths.lancedbStore` relativo de cúmulo. Upsert lineage con `superseded_by`; consulta híbrida con filtro duro pre-KNN. Target `wasm32-wasip1` no soportado. Compilación exige `protoc`.

## Delivery

| Campo | Valor |
|-------|-------|
| Crate | `sddia-infrastructure-lancedb-atoms` |
| Directorio | `SddIA/infrastructure/adapters/lancedb_atoms_repo/` |
| Substrato | Host nativo (no WASI) |