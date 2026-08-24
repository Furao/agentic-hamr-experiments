# Workflow Status

Project: open_platform | Profile: audited | Updated: 2026-08-24

| Step | Status | Updated | Notes |
|------|--------|---------|-------|
| ChangePlan(CR-01).4-loop1 | done | 2026-08-24 | Impact re-analysis found four HLR-19 offsets affect Mavlink GUMBO, generated policy/proofs, tests, and verification only; architecture/Rx/Tx/driver/VMM/schedule remain unaffected |
| ChangePlan(CR-01).5-loop1 | done | 2026-08-24 | Added W4 contract-regeneration-component-system verification wave for the offset correction |
| ChangePlan(CR-01).6-loop1 | done | 2026-08-24 | Revised plan written; status returned to Draft pending audited re-approval |
| ChangePlan(CR-01).AP1-loop1 | done | 2026-08-24 | Developer approved the material HLR-19 offset-correction plan revision |
| ChangeExec(CR-01).W4 | done | 2026-08-24 | Corrected HLR-19 offsets; requirements, contract, generated policy, tests, coverage, component verification, and system proof approved |
| CompGUMBOSpec(MavlinkFirewall)-W4 | done | 2026-08-24 | Corrected four HLR-19 command offsets and safe-access length bounds; tipe clean and zero-finding audit approved |
| CompGUMBOSpec(MavlinkFirewall)-W4.1 | done | 2026-08-24 | Updated source GUMBO predicates to v1 33–34/34–35 and v2 37–38/38–39 with minimum-length guards |
| CompGUMBOSpec(MavlinkFirewall)-W4.2 | done | 2026-08-24 | sireum hamr sysml tipe reports Well-formed |
| CompGUMBOSpec(MavlinkFirewall)-W4.3 | done | 2026-08-24 | Full-mode AP-1 through AP-9 re-audit found zero new or open findings |
| CompGUMBOSpec(MavlinkFirewall)-W4.4 | done | 2026-08-24 | No further contract revision required; corrected and superseded-offset demonstrations assigned to W4 CompDev tests |
| CompGUMBOSpec(MavlinkFirewall)-W4.AP1 | done | 2026-08-24 | Developer approved corrected HLR-19 contract and zero-finding audit |
| CodeGen-W4 | done | 2026-08-24 | Regenerated corrected GUMBO policy and attestations; report Success; editable CR-02 logging/test files preserved |
| CodeGen-W4.1 | done | 2026-08-24 | Reused approved Platform.sysml line 13 Microkit configuration and recorded workspace/output settings |
| CodeGen-W4.2 | done | 2026-08-24 | Code generation succeeded and rewove corrected command indices plus safe-access bounds into generated GumboLib Rust/spec functions |
| CodeGen-W4.3 | done | 2026-08-24 | Output confined to hamr/microkit; report has no warnings/errors; no removed elements or orphan cleanup |
| CodeGen-W4.4 | n/a | 2026-08-24 | Regeneration, not first generation; existing build script retained |
| ChangeExec(CR-01).W4-CodeGen-boundary | done | 2026-08-24 | Developer approved successful regeneration and continuation to CompDev |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-W4 | done | 2026-08-24 | Corrected-offset implementation/test evidence complete; coverage and Verus verification approved |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-W4.1 | done | 2026-08-24 | Model remains Well-formed and W4 generation is current |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-W4.2 | done | 2026-08-24 | Existing implementation consumes regenerated policy; no application logic change required |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-W4.3 | done | 2026-08-24 | Updated four blacklist fixtures and added implementation plus direct-GUMBOX near-miss regression tests for all superseded offsets |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-W4.4 | done | 2026-08-24 | 12 tests pass; fresh isolated coverage: initialize 5/5, timeTriggered 24/24, GUMBOX 36/36 functions and 240/240 lines |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-W4.5 | done | 2026-08-24 | No test iteration required; corrected drops and superseded-offset allows exercised on all four lanes |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-W4.AP1 | done | 2026-08-24 | Developer approved 12 passing tests and full application/GUMBOX coverage |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-W4.6 | done | 2026-08-24 | SYSTEM_MAKEFILE=custom.mk make verus: data 12 verified, GumboLib 0 errors, MavlinkFirewall 14 verified/0 errors |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-W4.7 | done | 2026-08-24 | No verification iteration required; regenerated offset predicates discharge existing filter/reconstruction boundary contracts |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-W4.AP2 | done | 2026-08-24 | Developer approved 14 verified/0 errors and unchanged justified external-body boundaries |
| SysGUMBOSysSpecCheck-W4 | done | 2026-08-24 | Existing HLR-19 whole-system property regenerated against corrected predicates; 21 VCs verify; developer approved |
| SysGUMBOSysSpecCheck-W4.1 | done | 2026-08-24 | Existing five-thread composition aliases and deployment-order schema remain current |
| SysGUMBOSysSpecCheck-W4.2 | done | 2026-08-24 | Existing four-lane HLR-19 property retains intended prohibited-command absence semantics |
| SysGUMBOSysSpecCheck-W4.3 | done | 2026-08-24 | Revised model type-checks Well-formed |
| SysGUMBOSysSpecCheck-W4.4 | done | 2026-08-24 | W4 CodeGen refreshed system VCs with corrected source predicates |
| SysGUMBOSysSpecCheck-W4.5 | done | 2026-08-24 | sys_mavlink_firewall_proof: 21 verified, 0 errors |
| SysGUMBOSysSpecCheck-W4.6 | done | 2026-08-24 | No proof iteration required |
| SysGUMBOSysSpecCheck-W4.AP1 | done | 2026-08-24 | Developer approved unchanged HLR-19 system intent and 21 verified/0 errors |
| ChangeExec(CR-01).W4-aggregate | done | 2026-08-24 | Rx/Mav/Tx tests pass (12/12/4); Rx 21, Mav 14, Tx 16 and system 21 verified; unchanged driver test/Verus blocked before driver code by missing seL4 SDK include environment |
| ChangeExec(CR-01).W4-non-impact | done | 2026-08-24 | Offset delta confined to Mavlink requirements, GUMBO predicates, generated policy/attestation, tests, and proof evidence; architecture/Rx/Tx/driver/VMM/schedule sources unchanged |
| ChangeExec(CR-01).AP1-W4 | done | 2026-08-24 | Developer approved W4 evidence with documented pre-existing driver environment limitation |
| ChangeExec(CR-01).2 | done | 2026-08-24 | W1–W4 complete; every wave gate approved |
| ChangeExec(CR-01).3 | done | 2026-08-24 | Requirements back-propagation complete, including corrected HLR-19 offsets and manual-acceptance record |
| ChangeExec(CR-01).4 | done | 2026-08-24 | Final gate: affected and adjacent tests/Verus plus 21-VC system proof pass; accepted driver host-environment limitation documented |
| ChangeExec(CR-01).5 | done | 2026-08-24 | Required report written at reports/CR-01-add-mavlink-firewall.md with deviations, non-impact evidence, and commit history |
| ChangeExec(CR-01).AP2 | done | 2026-08-24 | Developer approved completed CR-01 and final change report |
| ChangeExec(CR-02) | done | 2026-08-24 | One-wave logging change executed; tests/coverage/Verus passed; report approved |
| ChangeExec(CR-02).1 | done | 2026-08-24 | Plan approved/no open decisions; HEAD matches baseline 25f0491b and implementation impact remains current |
| ChangeExec(CR-02).2 | done | 2026-08-24 | W1 completed and approved; targeted gate passed |
| ChangeExec(CR-02).W1 | done | 2026-08-24 | Drop logging implemented; 10 tests pass; application/GUMBOX 100%; Verus 14 verified/0 errors; scoped diff clean |
| ChangeExec(CR-02).AP1-W1 | done | 2026-08-24 | Developer approved W1 tests, coverage, Verus, and scope evidence |
| ChangeExec(CR-02).3 | done | 2026-08-24 | Back-propagation non-impact confirmed; no requirements-level updates per approved plan |
| ChangeExec(CR-02).4 | done | 2026-08-24 | Approved component-only final gate reused fresh targeted tests/coverage and Verus evidence |
| ChangeExec(CR-02).5 | done | 2026-08-24 | Required CR-02 change report written with deviations and non-impact evidence |
| ChangeExec(CR-02).AP2 | done | 2026-08-24 | Developer approved completed change and CR-02 report |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-CR02 | done | 2026-08-24 | Logging delta, tests, full coverage, and Verus verification complete and approved |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-CR02.1 | done | 2026-08-24 | Model unchanged; generated code remains current for code-only logging delta |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-CR02.2 | done | 2026-08-24 | Added one Info-level, lane-specific log on each present-input policy-drop branch |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-CR02.3 | done | 2026-08-24 | Added serialized test observation for exact drop lane and allowed/no-input silence |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-CR02.4 | done | 2026-08-24 | Targeted 10 tests pass; initialize/timeTriggered 100%; GUMBOX 36/36 functions and 240/240 lines covered |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-CR02.5 | done | 2026-08-24 | No coverage iteration needed; all planned logging branches and negative cases exercised |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-CR02.AP1 | done | 2026-08-24 | Developer approved 10 passing tests, 100% application coverage, and 36/36 functions plus 240/240 GUMBOX lines |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-CR02.6 | done | 2026-08-24 | SYSTEM_MAKEFILE=custom.mk make verus: 14 verified, 0 errors |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-CR02.7 | done | 2026-08-24 | No verification iteration needed; filtering contracts remain unchanged |
| CompDev(seL4_MavlinkFirewall_MavlinkFirewall)-CR02.AP2 | done | 2026-08-24 | Developer approved 14 verified/0 errors; log_drop accepted as logging-only external body |
| ChangePlan(CR-02) | done | 2026-08-24 | Approved one-wave MAVLink firewall drop-logging plan |
| ChangePlan(CR-02).1 | done | 2026-08-24 | Direct request archived verbatim as immutable sketch; audited ChangeScope answers recorded |
| ChangePlan(CR-02).2 | done | 2026-08-24 | Baseline 25f0491b; tracked tree clean; unrelated untracked metadata and generated build/bin excluded |
| ChangePlan(CR-02).3 | done | 2026-08-24 | Logging is compatible with drop guarantees; present-input drops distinguished from no-input silence |
| ChangePlan(CR-02).4 | done | 2026-08-24 | Impact limited to MAVLink application, tests/test logging support, component evidence, and report |
| ChangePlan(CR-02).5 | done | 2026-08-24 | One CompDev wave ending in tests, 100% coverage, and MAVLink-component-only Verus gate |
| ChangePlan(CR-02).6 | done | 2026-08-24 | Draft plan written with no open Review Record decisions |
| ChangePlan(CR-02).AP1 | done | 2026-08-24 | Developer approved the plan |
| ChangePlan(CR-01) | done | 2026-08-21 | Approved plan at action-requests/CR-01-add-mavlink-firewall/change-plan.md |
| ChangePlan(CR-01).1 | done | 2026-08-21 | ChangeScope complete; sketch archived verbatim in canonical CR folder |
| ChangePlan(CR-01).2 | done | 2026-08-21 | Baseline 12d8c412; uncommitted working-tree content excluded except sketch provenance |
| ChangePlan(CR-01).3 | done | 2026-08-21 | Developer resolved header/payload boundary, malformed handling, framing-only validation, and TCP removal |
| ChangePlan(CR-01).4 | done | 2026-08-21 | Impact and explicit non-impact mapped across requirements, model, contracts, code, schedule, tests, verification, and hardware |
| ChangePlan(CR-01).5 | done | 2026-08-21 | Three increments: architecture/contracts/scaffold; Rx implementation; MAVLink implementation plus whole-system/hardware gates |
| ChangePlan(CR-01).6 | done | 2026-08-21 | Draft change-plan.md written with no open Review Record decisions |
| ChangePlan(CR-01).AP1 | done | 2026-08-21 | Developer approved the plan |
| ChangeExec(CR-01) | done | 2026-08-24 | W1–W4, back-propagation, final verification, manual acceptance, report, and completion review approved |
| ChangeExec(CR-01).1 | done | 2026-08-21 | Approved/no open decisions; drift to 386007af contains only CR plan, archived sketch, and workflow status and is disjoint from implementation impact |
| ChangeExec(CR-01).W1 | done | 2026-08-21 | Requirements/model/contracts/codegen/schedule/system-proof wave approved |
| ChangeExec(CR-01).W1-gate | done | 2026-08-21 | CR trace present; tipe and integration clean; Rx/Mav test scaffolds compile; 1950 ms schedule covers domain 6; system proof 21 verified/0 errors |
| ChangeExec(CR-01).W1-non-impact | done | 2026-08-21 | Driver/Tx/VMM application, interface, and contract sources unchanged; only global generated test-data generators changed for new shared types |
| ChangeExec(CR-01).AP1-W1 | done | 2026-08-21 | Developer approved W1 and continuation to separate RxFirewall increment |
| ChangeExec(CR-01).W2 | done | 2026-08-21 | RxFirewall routing implementation complete; test, coverage, specification-audit, and verification gates pass |
| ChangeExec(CR-01).W2-gate | done | 2026-08-21 | 12 tests pass; application and GUMBOX coverage 100%; firewall_core 40 and RxFirewall 21 Verus obligations verified with 0 errors |
| ChangeExec(CR-01).AP1-W2 | done | 2026-08-21 | Developer approved the RxFirewall wave and continuation to W3 |
| ChangeExec(CR-01).W3 | done | 2026-08-24 | MavlinkFirewall, VMM/image, system proof, and developer-attested manual hardware verification complete |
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
| ChangeExec(CR-01).W3-aggregate | done | 2026-08-24 | Rx/Mav/Tx tests pass; Rx 21, Mav 14, Tx 16 and system 21 verified; driver AArch64 release build passes; accepted host-tooling limitation documented |
| ChangeExec(CR-01).W3-hardware | done | 2026-08-24 | Developer attested that CR-01 was manually tested and verified, closing planned ZCU102/manual acceptance |
| ChangeExec(CR-01).AP1-W3 | done | 2026-08-24 | Developer manual-test/verification attestation closes W3 acceptance gate |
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
