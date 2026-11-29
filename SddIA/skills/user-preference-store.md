---
capabilities:
- user_preference_store
context: knowledge-management
contract: skills-contract v1.1.0
hash_signature: sha256:96f44d8fc47a8536765c241b4c59c76f62cf4c9533ab22b934e69897220837de
inputs:
- op: PUT | REVOKE | PURGE | QUERY | EXPORT
- revision: objeto UserPreference (PUT)
- spec: QuerySpec (QUERY)
- preference_id: string (PURGE)
name: user-preference-store
outputs:
- exitCode: 0 éxito
- result: preference_id / preferences / export
provides:
- contract: memory.pref_write
  id: memory:pref-write
  version: 1.0.0
- contract: memory.pref_query
  id: memory:pref-query
  version: 1.0.0
source_sha256: sha256:ba8a6bdc7c061dee42d03854489910b1da81eb87f042957802f1519eaf37f19a
uuid: 2fa83fc2-9897-498a-bda8-4eb155212a0d
version: 1.0.0
---

# Skill: user-preference-store

## Propósito

Store local de preferencias en `paths.userPreferencesStore`; capabilities `memory:pref-write` / `memory:pref-query`.

## Operación

Ops PUT|REVOKE|PURGE|QUERY|EXPORT vía cápsula `user-preference-store` (crate `user-preference-core`).
