---
capabilities:
- ephemeral_cache_purger
context: filesystem-ops
contract: tools-contract v1.5.0
domain_origin: SddIA
hash_signature: sha256:9f5c29a49f452b559630e1e0250e6b592d4bca9f9051b90be1071c2278ca5310
implementation_path_ref: SddIA/tools/ephemeral-cache-purger
name: ephemeral-cache-purger
source_sha256: sha256:7647fdcf1a96778680337833c3a17d9f1a17567f683c3f0b23970e11d6267fad
uuid: 8929eeea-5e5b-402a-aafa-4a9b429acaec
version: 1.0.0
---

# ephemeral-cache-purger

## Propósito

Purga determinista de caches efímeras Cursor bajo `/tmp/cursor-sandbox-cache`.

## Operación

`simulate: true` inventario; `false` purga. Regex jail + veto symlinks. Invocada desde `action:purge-sandbox-cache`.
