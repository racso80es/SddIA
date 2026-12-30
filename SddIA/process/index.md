# Índice de process (Core SddIA)

Contrato de familia: `process-contract.md` (no constituye un proceso ejecutable catalogado en esta tabla).

> **ABSTRACT-03:** process software-lifecycle + ciclo PR viven en packing `SddIA/library/codexes/codex-software-engineering/process/` (`directories.process_domain_roots`). No son filas ejecutables de este índice Core.

| Name | UUID | Versión | Context | Aliases | Descripción |
|------|------|---------|---------|---------|-------------|
| wave-zero-probe | a67df258-0f6a-47f0-a509-762511d892ee | 1.0.0 | quality-assurance, tool:sddia-audit-kit#persist | — | Sonda wave-zero: mismas tres fases con input axes (4 permuta |
| system-deep-audit | 4d88b7f5-b307-4d9c-b368-be3202eb7d99 | 1.0.0 | quality-assurance, tool:sddia-audit-kit#persist | — | Auditoría profunda en tres fases (snapshot, cognitiva read_o |
| llm-interaction-audit | 21d1c95c-e4e3-41cf-b225-c323459b58ca | 1.0.0 | quality-assurance, filesystem-ops, tracker-operations | — | Registro opt-in de interacciones LLM y fricción de ./sddia-r |
| instance-health-verify | 44f1b64c-8a88-4d1e-a8f5-6280b4a44ce2 | 1.0.0 | quality-assurance | — | Verificación post-deploy de instancia consumidor: unidades s |
| aiua-stimulus-processing | 6c595785-e386-402f-b570-0b2aa6343051 | 1.3.0 | ecosystem-evolution | — | Latido ontológico de la Aiúa: contexto LanceDB, inyección de |
| system-vitality-probe | b215b373-f6d3-4fb1-9d55-60eb260df5cc | 1.0.0 | quality-assurance | — | Sondas deterministas de invariantes no-proceso y HTTP de Kal |
| query-ecosystem-health | 2b337302-e794-46b8-ad4e-f65bafd21c94 | 1.0.0 | quality-assurance | — | Fusiona map-snapshot × territorio Argos/Radamanto/Cerbero y  |
| compile-ecosystem-map-snapshot | e7f09165-c445-49ae-965d-41abb4738679 | 1.0.0 | ecosystem-evolution | — | Precompila inventario esperado (tools/skills/daemons) en map |
| instance-creator | dead5ca7-c0b9-42ef-aad6-171991fb524f | 1.4.0 | ecosystem-evolution, filesystem-ops, system-operations | — | Despliegue hermético de instancia consumidor: topología .Sdd |
| evolution-audit | 8f4b09da-e277-4fc2-9890-8a363fa8a96f | 1.0.0 | quality-assurance, filesystem-ops | — | Auditoría periódica del registro evolution: inventario, relevancia, validación y persistencia oficial. |
| memory-evolution-ingest | eb50d05d-c8d8-4cb7-a7ed-4d296971cbe2 | 2.0.0 | ecosystem-evolution, event-routing | — | Ingesta Domain_Entity_Telemetry_Captured → vector_store/evolution |
| user-preference-ingest | `37f956c2-a8c2-4134-80bb-5d724169fbf9` | 2.0.0 | ecosystem-evolution, knowledge-management | — | Ingesta User_Preference_Change_Requested → store preferencias |
| event-bus-audit | 8d577a50-055a-40b9-b7e2-93e2d2415796 | 1.0.2 | quality-assurance | — | Auditoría empírica on-demand del bus EDA: escaneo ./.events, |
| kalma2-interact | acdb6c88-f0d9-4e10-9d2f-7e4b5401a892 | 1.1.1 | ecosystem-evolution | — | Proceso PoC Kalma2: síntesis Mayeuta lab ante prompt del cli |
| daemon-heartbeat-audit | f45bda9d-40d9-471e-82a1-b9404b5a0dfd | 2.0.0 | quality-assurance | — | Triaje Argos: suspend/crash + fagocitosis. |
| daemon-kill-switch | b0de6585-11fc-4b3c-8b19-ad6b727d820e | 2.0.0 | system-operations | — | Kill-Switch global: purga SIGTERM/SIGKILL de todos los Centi |
| governance-daemon-manager | 5a89793a-ba98-4b4f-9287-43c087e312df | 2.0.0 | system-operations | — | Actuador OS puro: start, status, kill de Centinelas indexado |
| daemon-creator | c172f130-532f-4714-be4e-fcd80b84a5dc | 1.0.1 | ecosystem-evolution | — | Proceso maestro para estandarizar y automatizar la creación de nuevos Centinelas (daemons) en el Core SddIA. |
| governance-daemon-manager | 5a89793a-ba98-4b4f-9287-43c087e312df | 2.0.0 | system-operations, ecosystem-evolution | — | Actuador OS puro: start, status, kill de Centinelas indexados bajo directories.daemons. |
| daemon-kill-switch | b0de6585-11fc-4b3c-8b19-ad6b727d820e | 2.0.0 | system-operations, ecosystem-evolution | — | Kill-Switch global: purga SIGTERM/SIGKILL de todos los Centinelas al apagar el Core. |
| daemon-heartbeat-audit | f45bda9d-40d9-471e-82a1-b9404b5a0dfd | 2.0.0 | quality-assurance, event-routing | — | Triaje Argos: suspend/crash skew + SSOT umbrales; fagocitosis residual. |
| phagocyte-recovered-fracture-pbis | e8f2a1b3-5c4d-4e6f-9a0b-1c2d3e4f5a7b | 1.0.0 | quality-assurance, ecosystem-evolution | — | Auto-poda PBI-FIX-FRACTURE recuperados (laudo B automático). |
| process-creator | 7c2d9e41-88a3-4f6b-9c12-4def01a2b3c4 | 1.0.0 | ecosystem-evolution | — | Proceso maestro para instanciar nuevos procesos en el Core SddIA y mantener el índice del directorio `process`. |
| skill-creator | b8c3d1e2-f4a5-4a6b-8c7d-0e1f2a3b4c5d | 1.0.0 | ecosystem-evolution | — | Proceso maestro para estandarizar y automatizar la creación de nuevas skills (definición física y lógica) en el Core SddIA. |
| action-creator | `b7e5be4e-83f2-4da4-a7f6-10eabb626715` | 1.0.0 | ecosystem-evolution | — | Proceso maestro para instanciar nuevas acciones (orquestaciones lógicas) en el Core SddIA y mantener el índice del directorio `actions`. |
| tool-creator | c4355159-b6ea-4201-973a-a08db5ce8156 | 1.1.0 | ecosystem-evolution | — | Forja de cápsulas tool con destino bifurcado por `scope` (`core` → `SddIA/tools/`; `local` → `.SddIA/tools/`) e índice sincronizado en cada ámbito. |
| agent-creator | e7d5087c-6d47-4890-9602-34962496b3bb | 1.0.0 | ecosystem-evolution | — | Proceso maestro para instanciar nuevas identidades operativas (Agentes) en el Core SddIA y mantener el índice soberano bajo `agents`. |
| task-queue-manager | 608ae470-4db2-4ae6-8bb8-7aa5949c208a | 1.0.0 | ecosystem-evolution, filesystem-ops | automatic_task | Meta-orquestación de **cola de tareas** para el Core SddIA. Expone el alias canónico legacy **`automatic_task`** (`process-contract v1.3.0`) hacia el mismo archivo físico. |
| sddia-difusion | de142ec3-4022-4ac1-bcf4-1b8490cabf9d | 1.0.0 | ecosystem-evolution | — | Proceso que cubre la **deuda** registrada al purgar la antigua acción de difusión: materializa la propagación controlada del Core SddIA hacia `.cursor/rules`, `.github` y homólogos, sin violar la frontera Acciones/Procesos. |
| norm-creator | a132a6fc-52c8-4795-8c68-a2897d456588 | 1.2.1 | ecosystem-evolution, knowledge-management | — | Creator de **`tactical-norm`** (`Library_Norm`): triaje, clasificación + UUID, destilación, materialización e **indexación** de `library_norms/index.md` según **`norms-contract.md`**. |
| codex-creator | dd9e13b2-fc07-40d2-95f5-b50ebd535a9e | 1.1.1 | ecosystem-evolution, knowledge-management | — | Creator de **`domain-codex`** (`Library_Codex`): inventario de normas, identidad, estrategia, materialización e **indexación** de `library_codexes/index.md` según **`codex-contract.md`**. |
| entity-manager | 62f08bbd-e9ce-479d-8d1b-792684e1bd26 | 2.0.0 | ecosystem-evolution | — | Gestor de Entidad: fachada sobre *-creator (piloto skill + event) con sello universal emit-domain-mutation. |
| event-creator | b28194d9-62a8-4cbc-9cbd-237e51e44333 | 1.2.0 | ecosystem-evolution | — | Proceso maestro para instanciar Clases de Evento ECST en `SddIA/events/` y mantener el índice del genoma. |
| route-domain-event | c8e91f2a-4b6d-4e1a-9f03-2d7e5a684b10 | 2.0.0 | event-routing, ecosystem-evolution | — | Orquestador bus EDA V3+: fan-out suscriptores, topología simétrica, testigos y cabeceras por estado. |
| route-telemetry | b2c3d4e5-f6a7-4890-b1c2-d3e4f5a6b7c8 | 2.0.0 | event-routing, ecosystem-evolution | — | Enrutador bus fractal `eda://telemetry/<event_id>` vía `EventManagerPort` → Radamanto (`radamanto-batch`). |
| route-orchestration | `04a6e28b-133b-4f21-9c7d-5de6d2c72ffe` | 2.0.0 | event-routing, ecosystem-evolution | — | Enrutador bus fractal `eda://orchestration/<event_id>` vía `EventManagerPort`. |
| route-domain | `e7ef42a4-c845-4414-9a40-fefbeafcf2ca` | 2.0.0 | event-routing, ecosystem-evolution | — | Enrutador bus fractal `eda://domain/<event_id>` vía `EventManagerPort`. |
| telemetry-batch-stub | f1e2d3c4-b5a6-4789-8c0d-1e2f3a4b5c6d | 2.0.0 | event-routing, quality-assurance | — | **Deprecated** — sustituido por `radamanto-batch` (Fase 4). |
| radamanto-batch | 2a3b4c5d-6e7f-4a8b-9c0d-1e2f3a4b5c6d | 2.0.0 | event-routing, quality-assurance, ecosystem-evolution | — | Batch Radamanto: Self-Healing Domain_Entity_* + Telemetry_Captured. |
| telemetry-compliance-audit | b3c4d5e6-f7a8-4901-b2c3-d4e5f6a7b8c9 | 2.0.0 | event-routing, quality-assurance | — | Auditoría cumplimiento termodinámico; fan-out telemetría (Fase 5). |
| cerbero-governance-react | `8d40f01c-799d-4d47-9c17-dee74d970bc3` | 2.0.0 | event-routing, knowledge-management | — | RBAC reactivo Self-Healing. |
| fix-tool-process | `1d9ef9a0-27c0-427b-b0d2-6d0292a6f553` | 2.0.0 | ecosystem-evolution, filesystem-ops, quality-assurance | — | Reparación sandbox; Argos `structure_valid` sin redención. |
| workspace-smoke | c4e8a1b2-3f5d-4a9c-8e7b-2d1f0a9b6c3e | 1.0.1 | quality-assurance | — | Smoke laboratorio: instanciación workspace dinámico (Telemetría Fase 2). |
| audit-thermodynamic-toll-failsoft | 2e8cd8cd-e0cd-4b0e-ae78-09150ab9c266 | 1.0.1 | chaos-engineering, quality-assurance | — | Audit Caos: `io-choke` + fail-soft Peaje Termodinámico (D3.13). |
| audit-telemetry-compliance-breach | fd2f075c-5d01-4b54-8b26-67678417e22b | 2.0.0 | chaos-engineering, quality-assurance, event-routing | — | Audit Caos: `schema-corruptor` → `Telemetry_Compliance_Breached`. |
| audit-sandbox-isolation-rbac | 242d937d-a0da-4d36-ab89-c0fbbc18c868 | 1.0.1 | chaos-engineering, quality-assurance | — | Audit Caos: `sandbox-breacher` + bloqueo Inocuidad workspace. |
| suite-creator | f3a1b2c3-d4e5-46f7-8901-234567890abc | 1.0.1 | ecosystem-evolution | — | Creator de **Suite** (ED Caos): validación, materialización e indexación bajo `suites/`. |
| execute-suite | a1b2c3d4-e5f6-4789-a012-3456789abcde | 1.0.1 | chaos-engineering, quality-assurance, ecosystem-evolution | — | Orquestador de Suites: sub-workspaces aislados por nodo + manifiesto Argos. |
| telegram-gateway | f5a6b7c8-d9e0-4f1a-b2c3-d4e5f6a7b8c9 | 1.0.2 | ecosystem-evolution, external-ingest | — | Aduana texto Telegram → eventos domain (`TelegramMessage_Received`, `Manual_Task_Requested`, `Kaizen_Idea_Captured`). |
| telegram-fallback-responder | `539ac2f6-2cfb-4f17-9eb4-d45405c74278` | 1.0.1 | ecosystem-evolution, external-ingest | — | Triaje inverso Telegram: Filtro C → Mayeuta → `send-telegram-notification`. |
| sync-client-assets | 0f6bf2ff-a067-46fb-9175-ee97e6a5dcd8 | 1.0.0 | ecosystem-evolution, knowledge-management | — | Sincronización unidireccional repositorio maestro → instancia cliente: 4 fases (Manifiesto-Local, Reclamacion, Aduana-Integridad, Inyeccion). Aduana SHA-256 pre-escritura. |
| tracker-description-sync | a3b4c5d6-e7f8-4890-a123-456789abcd01 | 1.0.3 | tracker-operations | — | update_issue_description con tracker_ref opaco. |
| tracker-backlog-query | d4e5f6a7-b8c9-4d0e-a12b-3b4c5d6e7f9a | 1.0.2 | tracker-operations | — | Consulta de backlog. Un list_issues. |
| tracker-sync-replay | e1f2a3b4-c5d6-4789-a012-3456789abc01 | 2.0.0 | tracker-operations | — | Replay de sincronización. Un fetch_issue y reaplicación. |
| tracker-stamp | f2a3b4c5-d6e7-4890-a123-456789abcdef | 2.0.0 | tracker-operations | — | Sello de ciclo vía tracker:lifecycle (fail-soft D5). |
| tracker-markdown-apply | b7c8d9e0-f123-4567-89ab-cdef01234567 | 2.0.0 | tracker-operations, filesystem-ops, source-control | — | Réplica del ítem por tracker:lifecycle. |


