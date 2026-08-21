# Workflow Status

Project: open_platform | Profile: audited | Updated: 2026-08-21

| Step | Status | Updated | Notes |
|------|--------|---------|-------|
| ChangePlan(CR-01) | done | 2026-08-21 | Approved plan at action-requests/CR-01-add-mavlink-firewall/change-plan.md |
| ChangePlan(CR-01).1 | done | 2026-08-21 | ChangeScope complete; sketch archived verbatim in canonical CR folder |
| ChangePlan(CR-01).2 | done | 2026-08-21 | Baseline 12d8c412; uncommitted working-tree content excluded except sketch provenance |
| ChangePlan(CR-01).3 | done | 2026-08-21 | Developer resolved header/payload boundary, malformed handling, framing-only validation, and TCP removal |
| ChangePlan(CR-01).4 | done | 2026-08-21 | Impact and explicit non-impact mapped across requirements, model, contracts, code, schedule, tests, verification, and hardware |
| ChangePlan(CR-01).5 | done | 2026-08-21 | Three increments: architecture/contracts/scaffold; Rx implementation; MAVLink implementation plus whole-system/hardware gates |
| ChangePlan(CR-01).6 | done | 2026-08-21 | Draft change-plan.md written with no open Review Record decisions |
| ChangePlan(CR-01).AP1 | done | 2026-08-21 | Developer approved the plan |
| ChangeExec(CR-01) | in-progress | 2026-08-21 | Draft workflow warning issued; executing approved CR-01 plan under audited profile |
| ChangeExec(CR-01).1 | done | 2026-08-21 | Approved/no open decisions; drift to 386007af contains only CR plan, archived sketch, and workflow status and is disjoint from implementation impact |
| ChangeExec(CR-01).2 | in-progress | 2026-08-21 | Executing W1 requirements/model/contracts/scaffold/schedule wave |
| ChangeExec(CR-01).W1 | done | 2026-08-21 | Requirements/model/contracts/codegen/schedule/system-proof wave approved |
| ChangeExec(CR-01).W1-gate | done | 2026-08-21 | CR trace present; tipe and integration clean; Rx/Mav test scaffolds compile; 1950 ms schedule covers domain 6; system proof 21 verified/0 errors |
| ChangeExec(CR-01).W1-non-impact | done | 2026-08-21 | Driver/Tx/VMM application, interface, and contract sources unchanged; only global generated test-data generators changed for new shared types |
| ChangeExec(CR-01).AP1-W1 | done | 2026-08-21 | Developer approved W1 and continuation to separate RxFirewall increment |
| ChangeExec(CR-01).W2 | done | 2026-08-21 | RxFirewall routing implementation complete; test, coverage, specification-audit, and verification gates pass |
| ChangeExec(CR-01).W2-gate | done | 2026-08-21 | 12 tests pass; application and GUMBOX coverage 100%; firewall_core 40 and RxFirewall 21 Verus obligations verified with 0 errors |
| ChangeExec(CR-01).AP1-W2 | done | 2026-08-21 | Developer approved the RxFirewall wave and continuation to W3 |
| ChangeExec(CR-01).W3 | in-progress | 2026-08-21 | Running MavlinkFirewall CompDev followed by whole-system and hardware verification |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall) | done | 2026-08-21 | W3 implementation, tests, full coverage, and Verus verification approved |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall).1 | done | 2026-08-21 | Model and generated scaffold inspected; contract/code boundary inconsistency found before implementation |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall).2-loop1 | done | 2026-08-21 | Contract loop-back resolved; implemented fail-closed generated-policy check and exact fixed-array reconstruction |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall).3 | done | 2026-08-21 | Added 10 manual, GUMBOX, property, and specification-audit tests covering framing, blacklist, reconstruction, and all lanes |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall).4 | done | 2026-08-21 | All tests pass; initialize/timeTriggered 100%; GUMBOX 36/36 functions and 240/240 lines covered |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall).5 | done | 2026-08-21 | Coverage iteration added initialization and per-lane malformed GUMBOX cases; no remaining gaps |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall).AP1 | done | 2026-08-21 | Developer approved 10 passing tests, 100% application coverage, and 36/36 functions plus 240/240 GUMBOX lines |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall).6 | done | 2026-08-21 | SYSTEM_MAKEFILE=custom.mk make verus: 14 verified, 0 errors |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall).7 | done | 2026-08-21 | No verification failures; generated-policy/reconstruction boundary discharges all component contracts |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall).AP2 | done | 2026-08-21 | Developer approved 14 verified/0 errors; filter_and_reconstruct boundary has exact reconstruction, allow-equivalence, and IPv4/UDP postconditions |
| SysGUMBOSysSpecCheck-W3 | done | 2026-08-21 | Regenerated HLR-19 proof passes after strengthened HLR-18 handshake; developer approved |
| SysGUMBOSysSpecCheck-W3.1 | done | 2026-08-21 | Existing five-thread composition and deployment-order schema remain current |
| SysGUMBOSysSpecCheck-W3.2 | done | 2026-08-21 | Existing four-lane HLR-19 prohibited-command absence property remains traced to system requirement |
| SysGUMBOSysSpecCheck-W3.3 | done | 2026-08-21 | Revised model type-checks Well-formed |
| SysGUMBOSysSpecCheck-W3.4 | done | 2026-08-21 | W3 regeneration refreshed system proof VCs for strengthened HLR-18 contracts |
| SysGUMBOSysSpecCheck-W3.5 | done | 2026-08-21 | sys_mavlink_firewall_proof: 21 verified, 0 errors |
| SysGUMBOSysSpecCheck-W3.6 | done | 2026-08-21 | No proof iteration required |
| SysGUMBOSysSpecCheck-W3.AP1 | done | 2026-08-21 | Developer approved unchanged HLR-19 intent and 21 verified/0 errors evidence |
| ChangeExec(CR-01).W3-aggregate | in-progress | 2026-08-21 | Rx/Mav/Tx tests pass; Rx 21, Mav 14, Tx 16 and system 21 verified; driver AArch64 release build passes, while host tests are incompatible with AArch64 inline assembly and standalone Verus exposes pre-existing logging-macro errors |
| ChangeExec(CR-01).W3-vmm | done | 2026-08-21 | Added four MavlinkFirewallRx queue APIs to vmm.c; get_FirewallRx now reads the filtered queue for the same lane when its direct Rx queue is empty |
| ChangeExec(CR-01).W3-image | done | 2026-08-21 | Updated custom.mk for MavlinkFirewall and HeaderPayloadPair queue; ZCU102 debug loader.img built successfully with Microkit SDK 2.2.0-dev (147.98 MiB) |
| CompGUMBOSpec(MavlinkFirewall)-W3-loop1 | done | 2026-08-21 | Strengthened HLR-18 Rx/Mav handshake and MAVLink well-formedness with valid header and declared-length agreement; approved |
| CompGUMBOSpec(MavlinkFirewall)-W3-loop1.1 | done | 2026-08-21 | Added valid_ipv4_udp_header_payload_pair and applied it to Rx guarantees, Mav input assumptions, and MAVLink well-formedness |
| CompGUMBOSpec(MavlinkFirewall)-W3-loop1.2 | done | 2026-08-21 | sireum hamr sysml tipe reports Well-formed |
| CompGUMBOSpec(MavlinkFirewall)-W3-loop1.3 | done | 2026-08-21 | AP-1 through AP-9 re-audit: zero findings; HLR-18 producer/consumer handshake now symmetric |
| CompGUMBOSpec(MavlinkFirewall)-W3-loop1.4 | done | 2026-08-21 | No further catalog revisions required; concrete reconstruction demonstrations remain assigned to CompDev.3 |
| CompGUMBOSpec(MavlinkFirewall)-W3-loop1.AP1 | done | 2026-08-21 | Developer approved the revised HLR-18 contract |
| CodeGen-W3-loop1 | done | 2026-08-21 | Regenerated Microkit artifacts with approved no-extra-flags command; editable regions preserved; output confined to hamr/microkit |
| CodeGen-W3-loop1.1 | done | 2026-08-21 | Reused approved Microkit, ../../hamr, workspace-root, and Platform.sysml line 13 configuration |
| CodeGen-W3-loop1.2 | done | 2026-08-21 | Code generation succeeded and emitted updated attestation/report |
| CodeGen-W3-loop1.3 | done | 2026-08-21 | HLR-18 woven into Rx/Mav APIs, GUMBOX, GumboLib, and system proof artifacts; no removed components or orphan cleanup |
| CodeGen-W3-loop1.4 | n/a | 2026-08-21 | Regeneration, not first generation; existing build.cmd retained |
| CompDev(seL4_RxFirewall_RxFirewall) | done | 2026-08-21 | W2 Rx routing implementation, tests, coverage, and verification approved |
| CompDev(seL4_RxFirewall_RxFirewall).1 | done | 2026-08-21 | Model Well-formed; generated crate current; missing build.cmd precondition repaired |
| CompDev(seL4_RxFirewall_RxFirewall).2 | done | 2026-08-21 | firewall_core composes valid_udp_frame from named framing predicates; UdpRepr::parse guarantees use named source-port, destination-port, declared-length, and valid-length specs; Rx classifier proves routing from parsed facts; only array copy is external |
| CompDev(seL4_RxFirewall_RxFirewall).3 | done | 2026-08-21 | Added 12 manual, GUMBOX, property, and specification-audit tests covering all lanes and failure cases |
| CompDev(seL4_RxFirewall_RxFirewall).4 | done | 2026-08-21 | All tests pass; application initialize/timeTriggered 100%; GUMBOX 39/39 functions and 321/321 lines covered |
| CompDev(seL4_RxFirewall_RxFirewall).5 | done | 2026-08-21 | Coverage iteration added per-lane direct/drop cases and initialization oracle; no remaining gaps |
| CompDev(seL4_RxFirewall_RxFirewall).AP1 | done | 2026-08-21 | Developer approved 12 passing tests and 100% application/GUMBOX coverage |
| CompDev(seL4_RxFirewall_RxFirewall).6 | done | 2026-08-21 | SYSTEM_MAKEFILE=custom.mk make verus: firewall_core 40 verified and RxFirewall 21 verified, 0 errors |
| CompDev(seL4_RxFirewall_RxFirewall).7 | done | 2026-08-21 | No verification failures; named UDP parser/framing specs retained and all obligations discharge |
| CompDev(seL4_RxFirewall_RxFirewall).AP2 | done | 2026-08-21 | Developer approved verification; split_frame is the sole non-logging external_body and has a concrete byte-copy postcondition |
| SysPlanAndReq | done | 2026-08-21 | CR-01 ConOps, system/component requirements, and data dictionary approved |
| SysPlanAndReq.1 | done | 2026-08-21 | ConOps drafted with verbatim concept/clarifications and CR-01 operational scenarios |
| SysPlanAndReq.2 | done | 2026-08-21 | REQ-001..REQ-025 drafted; TCP HLR-6 retired; audited gaps resolved |
| SysPlanAndReq.3 | done | 2026-08-21 | Rx, MAVLink, non-impact, and integration component requirements decomposed |
| SysPlanAndReq.4 | done | 2026-08-21 | 1600-byte raw, 42-byte header, 1558-byte MAVLink, lengths, and atomic pair defined |
| SysPlanAndReq.AP1 | done | 2026-08-21 | Developer approved requirements artifacts |
| SysModeling | done | 2026-08-21 | CR-01 architecture approved; full model type-check clean |
| SysModeling.1 | done | 2026-08-21 | Existing concern-separated SysMLv2 project structure retained |
| SysModeling.2 | done | 2026-08-21 | Added 42-byte header, 1558-byte MAVLink payload, and atomic sized pair types |
| SysModeling.3 | done | 2026-08-21 | Added MavlinkFirewall thread/process ports and VMM filtered-input ports; Rx/Tx/driver behavior ports otherwise retained |
| SysModeling.4 | done | 2026-08-21 | Added four Rx-to-MAVLink and four MAVLink-to-VMM connections plus domain 6 |
| SysModeling.5 | done | 2026-08-21 | `sireum hamr sysml tipe --sourcepath ../aadl-lib:. open_platform.sysml` reports Well-formed |
| SysModeling.AP1 | done | 2026-08-21 | Developer approved architecture |
| CompGUMBOSpec(RxFirewall) | done | 2026-08-21 | Developer approved revised HLR-traced Rx contract |
| CompGUMBOSpec(RxFirewall).1 | done | 2026-08-21 | Complete four-lane direct/MAVLink/drop/no-input contracts and output integration invariants written |
| CompGUMBOSpec(RxFirewall).2 | done | 2026-08-21 | Array-index crash resolved via abstract predicate; clean after UDP-helper refactor and HLR-ID guarantee split |
| CompGUMBOSpec(RxFirewall).3 | done | 2026-08-21 | Catalog audit: zero scored findings; specification-only because baseline GUMBOX is stale; abstract predicate follow-up recorded |
| CompGUMBOSpec(RxFirewall).4 | done | 2026-08-21 | UDP abstractions and HLR-5/13/18/15/17 identifiers applied; no catalog findings; CompDev concrete-copy follow-up retained |
| CompGUMBOSpec(RxFirewall).AP1 | done | 2026-08-21 | Developer approved contract with mandatory CompDev concrete-copy follow-up |
| CompGUMBOSpec(MavlinkFirewall) | done | 2026-08-21 | Developer approved HLR-19/21/22 contract |
| CompGUMBOSpec(MavlinkFirewall).1 | done | 2026-08-21 | HLR-19/21/22 four-lane framing, blacklist, malformed, allowed reconstruction, no-input, and output invariants written |
| CompGUMBOSpec(MavlinkFirewall).2 | done | 2026-08-21 | Type-check clean after replacing unsupported array-element casts with conversion helpers |
| CompGUMBOSpec(MavlinkFirewall).3 | done | 2026-08-21 | Specification-only catalog audit: zero scored findings; abstract reconstruction follow-up recorded |
| CompGUMBOSpec(MavlinkFirewall).4 | done | 2026-08-21 | No catalog revisions required; mandatory CompDev concrete reconstruction/framing tests retained |
| CompGUMBOSpec(MavlinkFirewall).AP1 | done | 2026-08-21 | Developer approved contract with mandatory CompDev reconstruction follow-up |
| SysGUMBOIntegrationCheck | done | 2026-08-21 | Eight architectural handshakes verified across 32 instantiated checks; non-vacuous pass |
| SysGUMBOIntegrationCheck.1 | done | 2026-08-21 | Iteration 1 bounds failure; iteration 2 `Integration constraints verified!`; documented integration_constraints directory was not emitted |
| SysGUMBOIntegrationCheck.2 | done | 2026-08-21 | Diagnosed missing local size guard in udp_length abstraction; no requirement weakness |
| SysGUMBOIntegrationCheck.3 | done | 2026-08-21 | Moved bounds into named UDP predicates, type-checked, and re-ran Logika successfully |
| CodeGen | done | 2026-08-21 | ZCU102_Impl Microkit regeneration succeeded; report/attestation emitted; new component/types under project output |
| CodeGen.1 | done | 2026-08-21 | Developer confirmed Microkit, ../../hamr, and no extra flags |
| CodeGen.2 | done | 2026-08-21 | Selected Platform.sysml line 13 ZCU102_Impl; reconciled new editable markers; rerun succeeded |
| CodeGen.3 | done | 2026-08-21 | Output confined to hamr/microkit; report Success/no warnings/errors; stale microkit.system_fixme removed; no removals/orphans |
| CodeGen.4 | n/a | 2026-08-21 | Regeneration of an existing project, not first generation |
| SysSchedDef | done | 2026-08-21 | Draft workflow: domain 6 follows Rx domain 5; slots total configured 1950 ms frame |
| SysSchedDef.1 | done | 2026-08-21 | Added 30 ms pacer and 300 ms MavlinkFirewall monitor slot after RxFirewall |
| SysSchedDef.2 | n/a | 2026-08-21 | Workflow step is explicitly TBD |
| SysGUMBOSysSpecCheck | done | 2026-08-21 | HLR-19 whole-system drop property approved; all 21 generated VCs verify |
| SysGUMBOSysSpecCheck.1 | done | 2026-08-21 | Added top-level ZCU102 composition aliases and exact deployment-order schema for all five threads |
| SysGUMBOSysSpecCheck.2 | done | 2026-08-21 | Added four-lane HLR-19 property: prohibited MAVLink input implies absent MavlinkFirewall output |
| SysGUMBOSysSpecCheck.3 | done | 2026-08-21 | `sireum hamr sysml tipe` reports Well-formed |
| SysGUMBOSysSpecCheck.4 | done | 2026-08-21 | Generated `sys_mavlink_firewall_proof`; concrete split/reconstruction library relations supplied; Verus: 21 verified, 0 errors |
| SysGUMBOSysSpecCheck.AP1 | done | 2026-08-21 | Developer approved system property and proof evidence |
