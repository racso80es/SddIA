---
feature_name: aut-339-sddia-aduana-di-migration
execution_id: "9d9e5f15-1b14-4b18-9bd8-38057eab7081"
branch: refactor/aut-339-sddia-aduana-di-migration
---

global: "APTO"
branch: "refactor/aut-339-sddia-aduana-di-migration"
pbi_archived: false

AC-1: "APTO"
AC-2: "APTO"
AC-3: "APTO"
AC-4: "APTO"
AC-5: "APTO"
AC-6: "APTO"

oracle_evidence: "docs/refactors/aut-339-sddia-aduana-di-migration/oracle-green.log"

checks:
  result:
    lib_sddia_aduana: "APTO"
    lib_execute_process: "APTO"
    lib_sddia_qa: "APTO"
    gate_no_env_bypass: "APTO"
    ka_tor_01: "APTO"

non_blocking_findings: "ac14 paralelo: carrera cleanup_test_pbis corregida en test helper; invoke_capability_with_runtime sin watchdog (solo dobles); sellado previo 41/perfil fue contingente si otros ELF ya estaban alineados"