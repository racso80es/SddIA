---
family: domain
index_version: "1.3.0"
maintained_by_agent: cumulo
indexed_at: "2026-07-19"
synchronization_note: "Cada fila debe coincidir con la cabecera YAML del archivo en esta carpeta. Incluye Domain_Entity_Telemetry_Captured (telemetria-activa)."
---

# Códice de Familia — `domain`

## Propósito

Chispas ontológicas (Nivel 3): verdad objetiva del ecosistema (PR, mutaciones genómicas, Self-Healing, snapshots de telemetría, fracturas, Kaizen).

| Campo | Valor |
|-------|-------|
| **Emisores autorizados** | Agentes Core: Cúmulo, Cerbero, **Radamanto** (Self-Healing + Telemetry_Captured); acciones `emit-*` indexadas |
| **Consumidor runtime** | `EventManagerPort` (`eda://domain/<event_id>`) → `route-domain` / `route-domain-event` |
| **Ingesta vectorial** | `Domain_Entity_Telemetry_Captured` → `memory-evolution-ingest` (no es CRUD `Domain_Entity_Updated`) |

## Catálogo de Clases ECST

| Archivo fuente | uuid | name | event_type | version | contract | context | Capabilities |
|----------------|------|------|------------|---------|----------|---------|--------------|
| `kaizen-friction-cluster-detected.md` | `be0a1b82-321b-4c10-9bcd-19e5b798f8c4` | kaizen-friction-cluster-detected | Kaizen_Friction_Cluster_Detected | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `kaizen_friction_cluster_detected` |
| `session-closed.md` | `e3201d6f-0f0b-43f6-890a-097339251d0c` | session-closed | Session_Closed | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `session_closed` |
| `tracker-issue-changed.md` | `394d59d7-b041-4fda-ba26-6dbacdd86369` | tracker-issue-changed | Tracker_Issue_Changed | 1.0.0 | events-contract v1.1.0 | tracker-operations | `tracker_issue_changed` |
| `pbi-cancelled.md` | `1dfdb877-ad6c-4fd5-b977-40aacdaa3fbd` | pbi-cancelled | PBI_Cancelled | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `pbi_cancelled` |
| `hu-refined.md` | `75df5b43-cbfe-436d-a969-1453f80f1e33` | hu-refined | HU_Refined | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `hu_refined` |
| `pbi-refined.md` | `2fbfdf71-b933-48e2-ae4a-8cfd750106ec` | pbi-refined | PBI_Refined | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `pbi_refined` |
| `delivery-committed.md` | `bd875067-006e-4b30-b824-7d0073cabd31` | delivery-committed | Delivery_Committed | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `delivery_committed` |
| `instance-torn-down.md` | `4ea892df-12a1-4c40-9b93-f2f3e559ea21` | instance-torn-down | Instance_Torn_Down | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `instance_torn_down` |
| `instance-deployed.md` | `a71b0d84-9e7b-414e-b935-f054d9539508` | instance-deployed | Instance_Deployed | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `instance_deployed` |
| `telegram-callback-received.md` | `e39a1c83-51ab-4a7c-81cf-5e10334afdee` | telegram-callback-received | TelegramCallback_Received | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `telegram_callback_received` |
| `aiua-process-requested.md` | `c9a6db76-5ae2-43d3-8b63-2d6ea08a5e8b` | aiua-process-requested | Aiua_Process_Requested | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `aiua_process_requested` |
| `ci-chronic-failure-detected.md` | `c55ef8cc-41b8-42af-a524-c58b847039a8` | ci-chronic-failure-detected | CI_Chronic_Failure_Detected | 1.0.0 | events-contract v1.1.0 | quality-assurance | `ci_chronic_failure_detected` |
| `email-quick-action-requested.md` | `43d84426-7bb6-4179-91a0-aee13581bff6` | email-quick-action-requested | Email_Quick_Action_Requested | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `email_quick_action_requested` |
| `user-preference-change-requested.md` | `78a7d612-42ef-48e0-ac2b-29f43256a753` | user-preference-change-requested | User_Preference_Change_Requested | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `user_preference_change_requested` |
| `user-preference-changed.md` | `52979b2f-d360-4ff1-ad06-ede046f870d3` | user-preference-changed | User_Preference_Changed | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `user_preference_changed` |
| `email-triaged.md` | `6a4b0e9a-42e1-425c-8a16-9344eae4f246` | email-triaged | Email_Triaged | 1.1.0 | events-contract v1.1.0 | ecosystem-evolution | `email_triaged` |
| `email-received.md` | `574fe330-137f-4f3a-b72d-dba189c6c406` | email-received | Email_Received | 1.0.0 | events-contract v1.1.0 | peripheral-sensing | `email_received` |
| `domain-entity-telemetry-captured.md` | `54a49fa7-8d45-4376-9aa1-deeebeb301ea` | domain-entity-telemetry-captured | Domain_Entity_Telemetry_Captured | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `domain_entity_telemetry_captured` |
| `vector-memory-indexed.md` | `5fc8293d-d853-4b20-8387-b039c9eb5438` | vector-memory-indexed | Vector_Memory_Indexed | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `vector_memory_indexed` |
| `thought-persisted.md` | `612a8b69-23fc-48d0-950e-28722ab084b9` | thought-persisted | Thought_Persisted | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `thought_persisted` |
| `domain-entity-deleted.md` | `a7c81b2f-b466-4b18-82c5-84ef0a5941b8` | domain-entity-deleted | Domain_Entity_Deleted | 1.1.0 | events-contract v1.1.0 | ecosystem-evolution | `domain_entity_deleted` |
| `domain-entity-updated.md` | `65dcff67-d392-4ab1-9977-2e320d3c8c34` | domain-entity-updated | Domain_Entity_Updated | 1.1.0 | events-contract v1.1.0 | ecosystem-evolution | `domain_entity_updated` |
| `domain-entity-created.md` | `1f518278-7a3d-4160-b757-a3661d263ec3` | domain-entity-created | Domain_Entity_Created | 1.1.0 | events-contract v1.1.0 | ecosystem-evolution | `domain_entity_created` |
| `pull-request-presented.md` | `5e488ae6-7cb2-4a2c-9725-4a7d4ce239ea` | pull-request-presented | PullRequest_Presented | 1.2.1 | events-contract v1.1.0 | ecosystem-evolution | `pull_request_presented`, `dlt_oracle_route` |
| `work-initiated.md` | `b7c8d9e0-f1a2-4b3c-8d7e-6f5a4b3c2d1e` | work-initiated | Work_Initiated | 1.0.1 | events-contract v1.1.0 | ecosystem-evolution | `work_initiated` |
| `validation-started.md` | `0b51c028-38f8-4c53-a994-30c2949e55b6` | validation-started | Validation_Started | 1.0.1 | events-contract v1.1.0 | ecosystem-evolution | `validation_started` |
| `tracker-sync-failed.md` | `a9b8c7d6-e5f4-4321-b987-6543210fedcc` | tracker-sync-failed | Tracker_Sync_Failed | 1.0.0 | events-contract v1.1.0 | tracker-operations | `tracker_sync_failed` |
| `pull-request-merged.md` | `cfb8ce66-784e-4826-8a0a-a20c671e3a60` | pull-request-merged | PullRequest_Merged | 1.1.1 | events-contract v1.1.0 | dlt-auditing | `pull_request_merged` |
| `system-fracture-detected.md` | `f8e3a1b2-c4d5-4e6f-9a0b-1c2d3e4f5a6b` | system-fracture-detected | System_Fracture_Detected | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `system_fracture_detected` |
| `fracture-pbi-materialized.md` | `6f4c2a81-9d3e-4b17-8a55-c0e1d2f3a4b5` | fracture-pbi-materialized | Fracture_Pbi_Materialized | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `fracture_pbi_materialized` |
| `kaizen-alert-required.md` | `a9b8c7d6-e5f4-4321-a987-6543210fedcb` | kaizen-alert-required | Kaizen_Alert_Required | 1.2.0 | events-contract v1.1.0 | quality-assurance | `kaizen_alert_required`, `doc_parity_debt` |
| `domain-entity-degraded.md` | `7a1b2c3d-4e5f-4a6b-8c9d-0e1f2a3b4c5d` | domain-entity-degraded | Domain_Entity_Degraded | 1.0.0 | events-contract v1.1.0 | quality-assurance | `domain_entity_degraded`, `self_healing_trigger` |
| `domain-entity-restored.md` | `8b2c3d4e-5f6a-4b7c-9d0e-1f2a3b4c5d6e` | domain-entity-restored | Domain_Entity_Restored | 1.0.0 | events-contract v1.1.0 | quality-assurance | `domain_entity_restored`, `self_healing_redemption` |
| `domain-entity-deprecated.md` | `4b5391d9-39ed-450c-8658-2fc3c8d7ec1b` | domain-entity-deprecated | Domain_Entity_Deprecated | 1.0.0 | events-contract v1.1.0 | quality-assurance | `domain_entity_deprecated`, `self_healing_death` |
| `telemetry-compliance-breached.md` | `a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5e` | telemetry-compliance-breached | Telemetry_Compliance_Breached | 1.0.0 | events-contract v1.1.0 | quality-assurance | `telemetry_compliance_breached`, `contract_audit_alert` |
| `suite-execution-requested.md` | `b3c4d5e6-f7a8-4b9c-8d0e-1f2a3b4c5d6f` | suite-execution-requested | Suite_Execution_Requested | 1.0.0 | events-contract v1.1.0 | chaos-engineering | `suite_execution_requested`, `chaos_campaign_stimulus` |
| `system-immunity-certified.md` | `c4d5e6f7-a8b9-4c0d-9e1f-2a3b4c5d6e7f` | system-immunity-certified | System_Immunity_Certified | 1.0.0 | events-contract v1.1.0 | quality-assurance | `system_immunity_certified`, `chaos_immunity_dlt` |
| `manual-task-requested.md` | `8e3d6ca1-6fc0-46a8-a3dc-b69b1856f613` | manual-task-requested | Manual_Task_Requested | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `manual_task_requested` |
| `kaizen-idea-captured.md` | `2662f3ae-53e8-48ff-9617-072b9ee15e5a` | kaizen-idea-captured | Kaizen_Idea_Captured | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `kaizen_idea_captured` |
| `telegram-message-received.md` | `9ffe78df-728b-4d11-8663-e6aed291720c` | telegram-message-received | TelegramMessage_Received | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `telegram_message_received` |
| `pull-request-audited.md` | `b21e89f7-66a8-4235-950c-d9c9efbd6359` | pull-request-audited | PullRequest_Audited | 1.0.0 | events-contract v1.2.0 | quality-assurance | `pull_request_audited`, `argos_verdict_ecst` |
| `pull-request-resealed.md` | `f1a2b3c4-d5e6-4789-a0b1-c2d3e4f5a6b7` | pull-request-resealed | PullRequest_Resealed | 1.0.0 | events-contract v1.1.0 | ecosystem-evolution | `pull_request_resealed` |
| `kalma2-process-requested.md` | `458c34a8-9ad5-4a40-88c4-0be1e5d9598e` | kalma2-process-requested | Kalma2_Process_Requested | 1.1.0 | events-contract v1.1.0 | ecosystem-evolution | `kalma2_process_requested` |

## Integridad

- **Clases:** 22 ECST en `SddIA/events/domain/`.
- **Regla de oro:** no mezclar telemetría cruda ni orquestación táctica en esta familia.
