---
feature_name: aut-256-runtime-proofs-status
created: "2026-12-15"
process: feature
purpose: Blueprint mecanizable — subcomando sddia-qa runtime-proofs-status --json (AUT-256)
base: main
scope: módulo runtime_proofs_status en sddia-qa (lib+bin) + registro main.rs + resolución cumulo.paths + vacunas TempDir --lib
branch_name: feat/aut-256-runtime-proofs-status
persist_ref: docs/features/aut-256-runtime-proofs-status
tracker_ref: AUT-256
document_id: PBI-CORE-RUNTIME-PROOFS-STATUS
depends_on: []
related:
  - CONTRABANDO_SUSTRATO
  - AUT-254
  - AUT-255
  - pr-close-governed
execution_id: "02441ebd-39a0-4d78-b3e0-e73d37b47347"
agent: dedalo
phase: diseno-blueprint
status: blueprint-ready
norm_ref: features-documentation-pattern
---

# Especificación técnica — aut-256-runtime-proofs-status (`AUT-256`)

Laudos bloqueados: `L-CMD`…`L-ANCHOR` (`clarify.md` / `objectives.md`). Esta spec fija contrato JSON, touchpoints, oráculos y límites; **no** reabre el laudo.

## 0. Inventario de evidencia (pre-blueprint)

| Hecho | Evidencia |
|-------|-----------|
| `sddia-qa` sin subcomando proofs-status | `SddIA/tools/sddia-qa/src/` — **ausente** `runtime_proofs_status.rs`; `usage()` / `match cmd` en `main.rs` no listan `runtime-proofs-status` |
| Anclas de registro (semilla locked) | `main.rs` `usage()` ~L43–L81; `match cmd` ~L213–L322 (offsets a revalidar en forja; ancla semántica = string + brazo `match`) |
| Lib `--lib` + hermanos RO | `lib.rs` exporta `iota_ci_smoke_asserts`, `repo_baseline_status` (AUT-255), `runtime_concurrency_status` (AUT-254) — el módulo nuevo **debe** vivir en lib |
| Topología ancla L110–L131 | `SddIA/core/cumulo.paths.json` SHA `48602be3`: `eda_instance.proofs` L112 (`.SddIA/proofs`), `eda_instance.dlt_reanchor` L113 (`.SddIA/dlt/reanchor-queue`), `paths.telemetryRoot` L127, `telemetryCardsRel` L128 (`cards/`), `telemetryClustersRel` L130 (`clusters/`) |
| Store ECST | Relativo canónico `.SddIA/runtime/events.redb` (`events-contract.md` / `DEFAULT_REDB_REL` en host); **no** hay clave dedicada en el rango L110–L131 — usar token relativo SSOT, no abs host |
| Atestaciones | `qa_attestation.rs`: `SCHEMA="qa-attestation/1.0"`, `NAMESPACE="qa-attestations"` bajo proofs; campos emitidos: `schema`, `branch`, `head_sha`, `tree_sha`, `verdict`, `qa_profile`, `issued_at`, `ttl_secs`, `correlation_id`, `execution_id`, `issuer_process` (+ `author` si existiera) |
| Fricción F4 | Familia `CONTRABANDO_SUSTRATO` / `[BYPASS_PROVISIONAL_IDE]` (~20–25 % Ciclo 2026-12-G) — este PBI entrega el contrato RO; no reescribe el Guardrail completo |
| Brecha Rama 1 | `pr-close-governed` necesita detalle estructurado + vigencia de `qa-attestation/1.0`, no solo conteo/nombres |

## 1. Superficie CLI (`CA-1` / `L-CMD` / `L-RO`)

### 1.1 Invocación canónica

```text
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-proofs-status --json
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-proofs-status --json --tracker-ref <ITEM>
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-proofs-status --json --commit <SHA>
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-proofs-status --json --branch <BRANCH>
SDDIA_ALLOW_STALE_RUNTIME=0 <sddia_qa_release> runtime-proofs-status --json --tracker-ref <ITEM> --commit <SHA> --branch <BRANCH>
```

- Subcomando: `runtime-proofs-status`.
- Flag obligatorio de salida máquina: `--json` (sin `--json` → stderr usage breve + exit `1`).
- Flags opcionales (valores no vacíos tras trim):
  - `--tracker-ref <ITEM>` → filtra `pr_merged`, `telemetry_cards`, y `matching_refs` de `reanchor-queue`.
  - `--commit <SHA>` → filtra/localiza `dlt_anchor` por `merge_commit_hash` / coincidencia en recibo.
  - `--branch <BRANCH>` → filtra `qa_attestations.items` por `branch` / `source_branch` (igualdad exacta tras trim; slug opcional vía misma regla que `branch_slug` solo si el fichero se nombra por slug — ver §3.3).
- `cwd` efectivo = raíz de repo vía `find_repo_root()`.
- **0** mutaciones: prohibido tocar `.SddIA/` (proofs/telemetry/runtime/dlt), Git, o disco fuera de stdout/stderr del proceso. **No** abrir `events.redb` en modo escritura ni compactar; solo `metadata` / existencia / tamaño / listado de vecinos `.bak`.

### 1.2 Registro en `main.rs` / `lib.rs`

| Touch | Cambio |
|-------|--------|
| `lib.rs` | `pub mod runtime_proofs_status;` (junto a `repo_baseline_status` y `runtime_concurrency_status`) |
| use | `sddia_qa::runtime_proofs_status` (módulo **público** en lib; evitar `mod` solo en bin) |
| `usage()` | Añadir: `runtime-proofs-status [--json] [--tracker-ref <ITEM>] [--commit <SHA>] [--branch <BRANCH>]` (ancla L43–L81) |
| `match cmd` | `"runtime-proofs-status" => runtime_proofs_status::run(&repo, rest)` (ancla L213–L322) |

## 2. Resolución de rutas (`L-PATHS`)

Resolver **exclusivamente** desde `repo.join("SddIA/core/cumulo.paths.json")` (falla clara si ausente/malformado → `success:false`).

| Clave JSON | Uso |
|------------|-----|
| `eda_instance.proofs` | Raíz proofs → `pr-merged/`, `qa-attestations/`, recibos Merkle `<event_id>.json` |
| `eda_instance.dlt_reanchor` | Cola `reanchor-queue` |
| `paths.telemetryRoot` | Prefijo telemetría |
| `paths.telemetryCardsRel` | Relativo cards bajo telemetryRoot |
| `paths.telemetryClustersRel` | Relativo clusters bajo telemetryRoot |

Derivados lógicos (relativos al repo, **nunca** abs host en JSON):

| Token lógico | Derivación |
|--------------|------------|
| `pr-merged/` | `{proofs}/pr-merged/` |
| `qa-attestations/` | `{proofs}/qa-attestations/` (`NAMESPACE` de `qa_attestation.rs`) |
| recibo Merkle | `{proofs}/<event_id>.json` |
| cards | `{telemetryRoot}/{telemetryCardsRel}` |
| clusters | `{telemetryRoot}/{telemetryClustersRel}` |
| `events.redb` | Token relativo canónico `.SddIA/runtime/events.redb` (SSOT contractual; no inventar abs). Si en forja aparece clave futura en `cumulo.paths.json`, preferirla sin hardcodear host |
| `.bak` | Misma carpeta que `events.redb` (hermanos `*.bak` / `events.redb*.bak` — contar ficheros cuyo nombre contiene `.bak` o termina en `.bak`; documentar regla exacta en implementación y tests) |

## 3. Contrato JSON `DOMAIN_BLIND` (`CA-1`…`CA-6` / `L-JSON` / `L-DA2` / `L-BLIND`)

### 3.1 Shape fijo (stdout, una línea JSON objeto)

```json
{
  "success": true,
  "pr_merged": {
    "tracker_ref": null,
    "exists": false,
    "size_bytes": 0,
    "merge_commit_hash": null,
    "event_id": null,
    "merged_at": null,
    "rel": null
  },
  "dlt_anchor": {
    "found": false,
    "lookup": null,
    "rel": null,
    "merkle_anchored": false,
    "merkle_root": null,
    "transaction_digest": null,
    "event_id": null,
    "merge_commit_hash": null
  },
  "qa_attestations": {
    "count": 0,
    "names": [],
    "items": []
  },
  "telemetry_cards": {
    "tracker_ref": null,
    "exists": false,
    "size_bytes": 0,
    "rel": null
  },
  "telemetry_clusters": {
    "count": 0,
    "max_name_bytes": 0,
    "within_128_bytes": true,
    "offenders": []
  },
  "runtime_store": {
    "events_redb": {
      "exists": false,
      "size_bytes": 0,
      "rel": ".SddIA/runtime/events.redb"
    },
    "bak_count": 0,
    "reanchor_queue": {
      "total_entries": 0,
      "matching_refs": 0,
      "rel": ".SddIA/dlt/reanchor-queue"
    }
  }
}
```

`success`: `true` si la resolución de paths y las sondas RO completaron sin error fatal de IO/parse de `cumulo.paths.json`; `false` → JSON best-effort + exit `1`.

### 3.2 Bloque `pr_merged` (`L-PRM` / `CA-2`)

- Sin `--tracker-ref`: `tracker_ref=null`; `exists=false` (no enumerar todo el directorio en v1 salvo que forja elija resumen `count` adicional **sin** romper shape — **preferir** shape fijo arriba; no ampliar sin SemVer documental).
- Con `--tracker-ref <ITEM>`: leer `{proofs}/pr-merged/<ITEM>.json` (basename seguro; rechazar `..` / separadores).
  - `exists`, `size_bytes`, `rel` = `pr-merged/<ITEM>.json` (relativo a proofs o compuesto lógico sin abs).
  - Campos desde JSON: `merge_commit_hash`, `event_id`, `merged_at` (null si ausentes).

### 3.3 Bloque `dlt_anchor` (`L-DLT` / `CA-2`)

Orden de lookup (fail-soft, primer hit gana; documentar en `lookup`):

1. Si hay `event_id` desde `pr_merged` (filtro tracker) → intentar `{proofs}/<event_id>.json`.
2. Si `--commit <SHA>` → escanear recibos en raíz de `proofs/` (`*.json` que **no** estén bajo subdirs `pr-merged/` / `qa-attestations/`) buscando `merge_commit_hash` == SHA (o campo equivalente en recibo); también probar basename `<SHA>.json` si aplica.
3. Si ambos filtros y (1) falló: usar (2).

Campos del recibo: `merkle_anchored` (bool), `merkle_root`, `transaction_digest`, más `event_id` / `merge_commit_hash` reflejados. `rel` = basename o `"<event_id>.json"` — **0** abs host.

### 3.4 Bloque `qa_attestations` (`L-QA` / `CA-3`)

- Listar RO `{proofs}/qa-attestations/*.json`.
- `count` = nº de ficheros listados (post-filtro si `--branch`).
- `names` = basenames relativos (orden lexicográfico estable).
- `items[]` — detalle estructurado por atestación `qa-attestation/1.0`:

| Campo JSON | Origen |
|------------|--------|
| `name` | basename del fichero |
| `schema` | `schema` |
| `branch` | `branch` |
| `source_branch` | alias de `branch` (mismo valor; contrato Rama 1) |
| `head_sha` | `head_sha` |
| `tree_sha` | `tree_sha` |
| `verdict` | `verdict` |
| `qa_profile` | `qa_profile` |
| `issuer_process` | `issuer_process` |
| `author` | `author` si existe, else `null` (o mapear desde `issuer_process` solo si laudo lo exige — preferir campo nativo + `issuer_process` siempre) |
| `correlation_id` | `correlation_id` |
| `execution_id` | `execution_id` |
| `issued_at` | `issued_at` |
| `ttl_secs` | `ttl_secs` |
| `age_secs` | `now - issued_at` en segundos (UTC); si `issued_at` inválido → `null` |
| `is_valid` | `schema==qa-attestation/1.0` parseable **y** `age_secs <= ttl_secs` (si faltan campos → `false`) |
| `expired` | `age_secs > ttl_secs` cuando ambos conocidos; else `false` si no parseable de tiempo |

Filtro `--branch <BRANCH>`: incluir item si `branch` o `source_branch` == BRANCH (trim), **o** si basename (sin `.json`) == `branch_slug(BRANCH)` (misma regla que `qa_attestation::branch_slug`).

JSON malformado: incluir en `names`/`count` si el fichero existe; en `items` emitir stub con `name`, `schema:null`, `is_valid:false` y resto null — **sin** paths abs.

### 3.5 Bloque `telemetry_cards` (`L-CARD`)

- Con `--tracker-ref`: existencia + `size_bytes` de `{cards}/<ITEM>.json` (o convención de nombre existente en cards — forja revalida extensión; default `.json`).
- Sin filtro: `exists=false`, `tracker_ref=null` (v1 no lista todas las cards).

### 3.6 Bloque `telemetry_clusters` (`L-CLUS` / `CA-4`)

Sobre entradas de `{clusters}/` (solo nombres de fichero/dir de primer nivel):

| Campo | Regla |
|-------|-------|
| `count` | nº de entradas |
| `max_name_bytes` | máximo de `name.as_bytes().len()` |
| `within_128_bytes` | `max_name_bytes <= 128` (margen bajo límite `ecryptfs` 143 B) |
| `offenders` | lista de nombres relativos (basenames) con `len > 128`, orden lex; vacía si ninguno |

### 3.7 Bloque `runtime_store` (`L-RT`)

- `events_redb.exists` / `size_bytes` / `rel` (token relativo).
- `bak_count`: nº de ficheros `.bak` en el directorio padre del store (regla fijada en §2).
- `reanchor_queue.total_entries`: nº de entradas (ficheros) en cola.
- `matching_refs`: si `--tracker-ref` (y/o `--commit` si el contenido JSON de la cola referencia el SHA), contar entradas cuyo contenido/nombre referencia el filtro; sin filtros → `matching_refs == total_entries` **o** `0` con semántica documentada — **elegir**: sin filtros, `matching_refs = total_entries` (identidad).

### 3.8 Invariantes DA-2 / DOMAIN_BLIND

- **0** rutas absolutas de host en **ningún** valor JSON (prefijo de directorio personal o temporal, o path absoluto genérico).
- Campos `rel` / `names` / `offenders` solo basenames o relativos lógicos bajo `.SddIA/…`.
- Prohibido hardcodear conteos de binarios, SHAs de cliente, o rutas IDE.
- Agnóstico de cliente (`L-BLIND`).

### 3.9 Pseudocódigo de recolección (solo lectura)

```text
repo = find_repo_root()
paths = load_json(repo / "SddIA/core/cumulo.paths.json")  // Err => success=false
proofs = repo / paths.eda_instance.proofs
reanchor = repo / paths.eda_instance.dlt_reanchor
tele_root = repo / paths.paths.telemetryRoot
cards = tele_root / paths.paths.telemetryCardsRel
clusters = tele_root / paths.paths.telemetryClustersRel
redb_rel = ".SddIA/runtime/events.redb"
redb = repo / redb_rel

filters = { tracker_ref?, commit?, branch? }

pr_merged = read_pr_merged_ro(proofs / "pr-merged", filters.tracker_ref)
dlt_anchor = locate_merkle_ro(proofs, pr_merged.event_id, filters.commit)
qa_attestations = list_and_detail_attestations_ro(proofs / "qa-attestations", filters.branch)
telemetry_cards = card_stat_ro(cards, filters.tracker_ref)
telemetry_clusters = cluster_health_ro(clusters)  // count, max_name_bytes, within_128, offenders
runtime_store = {
  events_redb: meta_ro(redb, redb_rel),
  bak_count: count_bak_ro(redb.parent()),
  reanchor_queue: queue_stats_ro(reanchor, filters)
}
// sanitize_da2(entire value)
print JSON; exit 0 if success else 1
```

## 4. Módulo y lib (`L-MOD` / `L-TEST`)

### 4.1 Touch list

| Path | Cambio |
|------|--------|
| `SddIA/tools/sddia-qa/src/runtime_proofs_status.rs` | **Nuevo** — `run`, `collect_proofs_status`, helpers RO, `#[cfg(test)]` TempDir |
| `SddIA/tools/sddia-qa/src/lib.rs` | `pub mod runtime_proofs_status;` |
| `SddIA/tools/sddia-qa/src/main.rs` | usage + match + use |

**No tocar:** Guardrail Densidad de Prompt, consumidores F4, contenido de `cumulo.paths.json`, mutators DLT/QA, `qa_attestation.rs` (solo lectura de su contrato de esquema).

### 4.2 API sugerida

```rust
pub fn run(repo: &Path, args: &[String]) -> i32;

/// Núcleo puro testable (sin println).
pub fn collect_proofs_status(
    repo: &Path,
    tracker_ref: Option<&str>,
    commit: Option<&str>,
    branch: Option<&str>,
) -> Result<serde_json::Value, String>;
```

Reutilizar patrón DA-2 de hermanos (`json_has_absolute_host_paths` / sanitize) cuando exista en `repo_baseline_status`.

## 5. Oráculos mecánicos (`CA-1`…`CA-6` / KZ-PRM-01)

Vacunas `--lib` (`cargo test -p sddia-qa --lib` vía `sddia-qa run-cargo-test` / Cerbero) sobre `tempfile::TempDir` con mini-`cumulo.paths.json` + árbol `.SddIA/…` sintético.

| ID | Caso | Expectativa |
|----|------|-------------|
| AC-1a | CLI release + `--json` (+ filtros) | JSON con **todos** los bloques; 0 paths abs host (DA-2) |
| AC-2a | `pr-merged/<ITEM>.json` + recibo `{event_id}.json` | `pr_merged` campos; `dlt_anchor.found` vía `event_id` |
| AC-2b | Lookup por `--commit` / `merge_commit_hash` | `dlt_anchor` resuelve sin tracker |
| AC-3a | Atestaciones + vigencia | `items` con `is_valid`/`expired`/`age_secs`; `--branch` filtra |
| AC-4a | clusters nombre ≤128 B | `within_128_bytes=true`, `offenders=[]` |
| AC-4b | cluster offender >128 B | `within_128_bytes=false`, basename en `offenders` |
| AC-5a | `.bak` vecinos de redb | `bak_count` coherente |
| AC-5b | `reanchor-queue` | `total_entries` / `matching_refs` |
| AC-6 | Estática / asserts | DOMAIN_BLIND; paths vía `cumulo.paths.json` en TempDir |

Nombres de test sugeridos:

- `aut256_paths_resolve_via_cumulo_paths_json`
- `aut256_pr_merged_and_merkle_by_event_id`
- `aut256_merkle_by_merge_commit_hash`
- `aut256_qa_attestations_detail_and_branch_filter`
- `aut256_clusters_within_128_and_offenders`
- `aut256_bak_count_and_reanchor_queue`
- `aut256_json_has_no_absolute_host_paths`

**Ola 0 (rojo)** → `docs/features/aut-256-runtime-proofs-status/oracle-red.log` (Tekton):

1. `runtime-proofs-status` ausente → `comando desconocido`.
2. Fichero `runtime_proofs_status.rs` inexistente.
3. Filtro `--lib aut256_` ausente/rojo.

## 6. Documentación de fase

Ya materializados: `clarify.md`, `objectives.md`. Esta `spec.md` + `plan.md` completan **Diseño de Blueprint**. Sin `*.json` paralelos de fase bajo `persist_ref`. El runtime gestiona `_agent_handoff.md` — no editarlo.

## 7. Fuera de alcance (reafirmado)

- Mutaciones de `.SddIA/`, Git, reanchor, escritura de atestaciones/recibos, compactación `events.redb`.
- Sustitución completa del Guardrail de Densidad de Prompt fuera de entregar el contrato F4.
- Hardcodes de conteos de binarios o rutas absolutas de host en prod/tests.
- Semillas Kaizen bajo `docs/todos/` (Cumulo / `Kaizen_Alert_Required`).
- Reabrir laudos Mayeuta `L-CMD`…`L-ANCHOR`.
