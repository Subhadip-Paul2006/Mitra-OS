# Architecture decisions

All decisions remain **PROPOSED** until an authorized implementation and target-device validation. [ADR-0001 through ADR-0015](ADR-0001.md) are the Phase 01 foundation series; [Phase 02](../architecture/runtime/INDEX.md) adds:

| Decision | ADR |
|---|---|
| Async executor | [0016](ADR-0016.md) |
| Event routing | [0017](ADR-0017.md) |
| Task admission | [0018](ADR-0018.md) |
| Lifecycle and attempts | [0019](ADR-0019.md) |
| Cancellation | [0020](ADR-0020.md) |
| Adaptive resources | [0021](ADR-0021.md) |
| Windows topology | [0022](ADR-0022.md) |
| IPC | [0023](ADR-0023.md) |
| Configuration | [0024](ADR-0024.md) |
| Subsystem registration | [0025](ADR-0025.md) |
| Durable recovery | [0026](ADR-0026.md) |
| Authorization | [0027](ADR-0027.md) |
| Unified AI provider gateway | [0028](ADR-0028.md) |
| Deterministic-first execution | [0029](ADR-0029.md) |
| Capability-based model selection | [0030](ADR-0030.md) |
| Strict free-tier enforcement | [0031](ADR-0031.md) |
| Credential scope management | [0032](ADR-0032.md) |
| Quota reservation and accounting | [0033](ADR-0033.md) |
| Provider circuit breakers | [0034](ADR-0034.md) |
| Context hierarchy | [0035](ADR-0035.md) |
| Response caching | [0036](ADR-0036.md) |
| Structured response validation | [0037](ADR-0037.md) |
| Optional local inference | [0038](ADR-0038.md) |
| Multi-agent execution budgets | [0039](ADR-0039.md) |
| Medical intelligence isolation | [0040](ADR-0040.md) |
| Sensitive-data provider eligibility | [0041](ADR-0041.md) |
| Local-first persistent memory | [0042](ADR-0042.md) |
| SQLite storage for memory | [0043](ADR-0043.md) |
| FTS5 and keyword-first retrieval | [0044](ADR-0044.md) |
| Optional hybrid retrieval | [0045](ADR-0045.md) |
| Optional embeddings | [0046](ADR-0046.md) |
| Memory admission pipeline | [0047](ADR-0047.md) |
| Memory consolidation and forgetting | [0048](ADR-0048.md) |
| Temporal memory | [0049](ADR-0049.md) |
| Sensitive-data isolation | [0050](ADR-0050.md) |
| User-controlled forgetting | [0051](ADR-0051.md) |
| Context integration with Phase 03 intelligence | [0052](ADR-0052.md) |
| Backup and portability | [0053](ADR-0053.md) |
| Local-first voice processing | [0054](ADR-0054.md) |
| Windows audio capture | [0055](ADR-0055.md) |
| Audio preprocessing | [0056](ADR-0056.md) |
| Wake-word engine selection | [0057](ADR-0057.md) |
| Voice activity detection | [0058](ADR-0058.md) |
| Speech recognition gateway | [0059](ADR-0059.md) |
| Multilingual and code-switching support | [0060](ADR-0060.md) |
| Custom voice commands | [0061](ADR-0061.md) |
| Speaker recognition limitations | [0062](ADR-0062.md) |
| Speech generation gateway | [0063](ADR-0063.md) |
| Barge-in and emergency interruption | [0064](ADR-0064.md) |
| Low-resource voice profiles | [0065](ADR-0065.md) |
| Voice privacy and biometric isolation | [0066](ADR-0066.md) |
| Offline voice operation | [0067](ADR-0067.md) |
| Hybrid connectors | [0068](ADR-0068.md) |
| Connector isolation | [0069](ADR-0069.md) |
| OAuth credential handling | [0070](ADR-0070.md) |
| Google Calendar local-first sync | [0071](ADR-0071.md) |
| Offline mutation queues | [0072](ADR-0072.md) |
| Connector manifest format | [0073](ADR-0073.md) |
| Permission model | [0074](ADR-0074.md) |
| MCP trust boundaries | [0075](ADR-0075.md) |
| Browser-assisted integration | [0076](ADR-0076.md) |
| Caching and retention | [0077](ADR-0077.md) |
| Rate-limit management | [0078](ADR-0078.md) |
| Resource-aware lifecycle | [0079](ADR-0079.md) |
| Research subsystem architecture | [0080](ADR-0080.md) |
| HTTP-first retrieval hierarchy | [0081](ADR-0081.md) |
| Search provider abstraction | [0082](ADR-0082.md) |
| Obscura integration UNVERIFIED | [0083](ADR-0083.md) |
| Browser session isolation | [0084](ADR-0084.md) |
| Browser security controls | [0085](ADR-0085.md) |
| Evidence provenance model | [0086](ADR-0086.md) |
| Claim validation state machine | [0087](ADR-0087.md) |
| Citation verification | [0088](ADR-0088.md) |
| Research memory boundaries | [0089](ADR-0089.md) |
| Research budgets and stopping conditions | [0090](ADR-0090.md) |
| Long-running research and recovery | [0091](ADR-0091.md) |
| Report generation and export | [0092](ADR-0092.md) |
| Resource-aware browsing profiles | [0093](ADR-0093.md) |
| Documentation-only execution boundary | [0094](ADR-0094.md) |
| Durable scheduling architecture | [0095](ADR-0095.md) |
| Task lifecycle | [0096](ADR-0096.md) |
| Recurrence semantics | [0097](ADR-0097.md) |
| Workflow execution model | [0098](ADR-0098.md) |
| Idempotency and execution guarantees | [0099](ADR-0099.md) |
| Proactive agent supervision | [0100](ADR-0100.md) |
| Approval policy | [0101](ADR-0101.md) |
| Notification routing | [0102](ADR-0102.md) |
| Windows background execution | [0103](ADR-0103.md) |
| Offline automation | [0104](ADR-0104.md) |
| Recovery checkpoints | [0105](ADR-0105.md) |
| Resource-aware scheduling | [0106](ADR-0106.md) |
| Emergency stop | [0107](ADR-0107.md) |
| Agent delegation | [0108](ADR-0108.md) |
| Mitra Code technology adoption policy | [0109](ADR-0109.md) |
| Windows API strategy for Mitra System | [0110](ADR-0110.md) |
| Rust FFI integration for Windows APIs | [0111](ADR-0111.md) |
| Process management on Windows | [0112](ADR-0112.md) |
| File system permissions on Windows | [0113](ADR-0113.md) |
| UI Automation and window management boundaries | [0114](ADR-0114.md) |
| Audio hardware integration on Windows | [0115](ADR-0115.md) |
| Hardware capability registry design | [0116](ADR-0116.md) |
| Windows security model — UAC, ACL, integrity levels | [0117](ADR-0117.md) |
| Background execution lifecycle on Windows | [0118](ADR-0118.md) |
| Resource management and admission control | [0119](ADR-0119.md) |
| Low-memory architecture for 4 GB RAM target | [0120](ADR-0120.md) |
| System event routing architecture | [0121](ADR-0121.md) |
| Privacy and data protection for Windows system access | [0122](ADR-0122.md) |
| Windows compatibility matrix | [0123](ADR-0123.md) |
| Mitra Health Subsystem Architecture | [0124](ADR-0124.md) |
| Health Request Classification and Safety Boundaries | [0125](ADR-0125.md) |
| Clinical Safety Engine Design | [0126](ADR-0126.md) |
| Emergency Handling Policy | [0127](ADR-0127.md) |
| Personal Health Vault and Encryption | [0128](ADR-0128.md) |
| Health Memory Architecture | [0129](ADR-0129.md) |
| Medical Document Processing Pipeline | [0130](ADR-0130.md) |
| Medication Reminders Design | [0131](ADR-0131.md) |
| Appointment and Follow-up Workflows | [0132](ADR-0132.md) |
| Symptom Journal Design | [0133](ADR-0133.md) |
| Health Information Retrieval and Source Provenance | [0134](ADR-0134.md) |
| Multilingual Health Interaction | [0135](ADR-0135.md) |
| Health Model Routing | [0136](ADR-0136.md) |
| Privacy, Regulatory, and Security Framework | [0137](ADR-0137.md) |
| GUI Framework Selection | [0138](ADR-0138.md) |
| Desktop Shell Architecture | [0139](ADR-0139.md) |
| Local IPC Design | [0140](ADR-0140.md) |
| System Tray Design | [0141](ADR-0141.md) |
| Command Launcher Design | [0142](ADR-0142.md) |
| Conversation Rendering Design | [0143](ADR-0143.md) |
| Voice UI Design | [0144](ADR-0144.md) |
| Permission Center Design | [0145](ADR-0145.md) |
| Onboarding Design | [0146](ADR-0146.md) |
| Model Management Design | [0147](ADR-0147.md) |
| Installer Format Selection | [0148](ADR-0148.md) |
| Update Security Design | [0149](ADR-0149.md) |
| Application Lifecycle Design | [0150](ADR-0150.md) |
| Accessibility Design | [0151](ADR-0151.md) |
| Low-Memory UI Design | [0152](ADR-0152.md) |

ADR-0005 already proposes SQLite as a candidate; ADR-0026 adds the external-effect recovery contract without superseding that storage choice. ADR-0043 refines SQLite as the Phase 04 memory storage engine. The [requirements matrix](../requirements/PHASE_02_TRACEABILITY.md) maps the future evidence needed.
