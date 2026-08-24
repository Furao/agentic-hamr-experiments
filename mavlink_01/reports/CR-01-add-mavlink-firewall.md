# Change Report — CR-01 Add MAVLink Firewall

| Field | Value |
|---|---|
| **Change ID** | CR-01 |
| **Date** | 2026-08-24 |
| **Summary** | Added an inbound MAVLink firewall and corrected HLR-19 command-field offsets |
| **Scope** | Requirements, SysMLv2 architecture/contracts, generated Microkit/Rust artifacts, Rust components, VMM integration, schedule, tests, and proofs |
| **Verification** | Model Well-formed; Rx 12 tests/21 verified; Mavlink 12 tests/14 verified; Tx 4 tests/16 verified; system proof 21 verified; ZCU102/manual acceptance attested by developer |
| **Plan** | `action-requests/CR-01-add-mavlink-firewall/change-plan.md` |
| **Provenance** | `action-requests/CR-01-add-mavlink-firewall/updated_reqs.md` |

## 1. Requirements Changes

CR-01 added `REQ-001` through `REQ-025` without renumbering existing source HLRs.
It retired `RC_INSPECTA_00-HLR-6` (inbound TCP allowance) and retained HLR-5,
HLR-13, HLR-15, HLR-17, HLR-18, HLR-19, HLR-21, and HLR-22 traceability.

| Area | Result |
|---|---|
| Architecture | Five-component inbound path: Driver → RxFirewall → direct VMM or MavlinkFirewall → VMM; outbound path unchanged |
| Rx policy | Allowed ARP/non-ArduPilot UDP direct; GCS 14550 → ArduPilot 14562 routed atomically to MavlinkFirewall; inbound TCP and invalid traffic dropped |
| MAVLink policy | v1/v2 framing and declared-length checks; malformed messages and flash-bootloader `COMMAND_INT`/`COMMAND_LONG` dropped; allowed frames reconstructed exactly |
| Data | Added 42-byte header, 1558-byte MAVLink payload, lengths, and atomic `HeaderPayloadPair` |
| Verification | Full changed-component application/GUMBOX coverage, component Verus, system proof, and manual ZCU102 acceptance |

The developer corrected HLR-19 on 2026-08-24. `MavlinkPayload` is indexed from the
MAVLink magic byte at zero; the command field is now:

| Message | v1 | v2 |
|---|---:|---:|
| `COMMAND_INT` (75) | bytes 33–34 | bytes 37–38 |
| `COMMAND_LONG` (76) | bytes 34–35 | bytes 38–39 |

The correction was back-propagated into `requirements/component-requirements.md` and
`requirements/data-dictionary.md`. `REQ-013`, `REQ-014`, `MAV-003`, and `MAV-004`
retain their stable IDs and policy intent.

## 2. Model and Contract Changes

| Requirement(s) | Model element | File | Validation |
|---|---|---|---|
| REQ-002–004, REQ-018–020 | `MavlinkFirewall`, process wrappers, four-lane connections, domain 6, paired data types | `sysmlv2/open_platform/*.sysml` | HAMR SysML type-check: `Well-formed!` |
| REQ-005–010, REQ-021 | RxFirewall four-lane direct/MAVLink/drop contracts | `open_platform_Software.sysml`, `GumboLib.sysml` | Contract audit clear; integration check passed |
| REQ-011–017, REQ-021 | MavlinkFirewall framing, blacklist, malformed, copy, and no-input contracts | `open_platform_Software.sysml`, `GumboLib.sysml` | AP-1–AP-9 audit: zero findings |
| REQ-013–014 | Corrected HLR-19 offset predicates and safe-access bounds 35/36/39/40 | `GumboLib.sysml` | Type-check clean; generated Rust/spec functions inspected |
| REQ-013–014, REQ-022 | Four-lane prohibited-command absence composition property | `Platform.sysml` | `sys_mavlink_firewall_proof`: 21 verified, 0 errors |

The W4 offset correction did not alter architecture, ports, types, connections,
deployment, or schedule.

## 3. Code Changes

### 3.1 Auto-generated artifacts

| Artifact | Result |
|---|---|
| `hamr/microkit/crates/GumboLib/src/lib.rs` | Generated executable and Verus predicates use corrected offsets and minimum lengths |
| Generated Rx/Mavlink bridges and GUMBOX | Contracts woven into APIs and test oracles |
| `hamr/microkit/crates/sys_mavlink_firewall_proof/` | System VCs generated from the four-lane HLR-19 property |
| `hamr/microkit/attestation/sysml_attestation_report.json` | Regenerated model/code attestation |
| `hamr/microkit/reporting/codegen_report_sysml.json` | Codegen `Success`, no warnings or errors |
| Microkit component/type/queue artifacts | Added the firewall component and atomic header/payload queues |

### 3.2 Developer-written artifacts

| Artifact | Result |
|---|---|
| `seL4_RxFirewall_RxFirewall_app.rs` and `firewall_core` | Implemented fail-closed network parsing, direct routing, atomic split routing, and TCP rejection |
| `seL4_MavlinkFirewall_MavlinkFirewall_app.rs` | Uses the generated policy and reconstructs allowed frames at one explicit fixed-array proof boundary |
| MavlinkFirewall `tests.rs` | Corrected all four blacklist fixtures; added all-lane superseded-offset near misses and direct GUMBOX policy probes |
| `hamr/microkit/vmm/src/vmm.c` | Added four filtered inbound queue APIs and lane-preserving fallback consumption |
| `hamr/microkit/custom.mk` / schedule | Integrated the new component/type queue and scheduled domain 6 after RxFirewall |

## 4. Traceability

### 4.1 Requirements to model and code

| Requirement | Model/contract | Implementation |
|---|---|---|
| REQ-007–010 | Rx routing and exclusivity guarantees | RxFirewall classifier/split logic |
| REQ-011–012, REQ-017 | `mavlink_wellformed`, malformed/no-input guarantees | Generated predicate plus fail-closed application path |
| REQ-013 | v1/v2 `COMMAND_INT` corrected-offset predicates | Generated GumboLib policy used by MavlinkFirewall |
| REQ-014 | v1/v2 `COMMAND_LONG` corrected-offset predicates | Generated GumboLib policy used by MavlinkFirewall |
| REQ-015 | Reconstruction predicate | `filter_and_reconstruct` exact 42+1558 byte reconstruction |
| REQ-022 | Component and composition contracts | Component crates and `sys_mavlink_firewall_proof` |

### 4.2 Requirements to tests

| Requirement | Test evidence |
|---|---|
| REQ-011, REQ-012, REQ-017 | `allowed_v1_v2_unsigned_and_signed_reconstruct_exactly`, `malformed_framing_and_declared_lengths_drop`, `initialization_and_no_input_emit_nothing` |
| REQ-013, REQ-014 | `all_flash_bootloader_encodings_drop_on_every_lane`, `corrected_offsets_are_blacklisted_and_superseded_offsets_are_allowed` |
| REQ-013, REQ-014 regression | `superseded_command_offsets_are_not_blacklisted` |
| REQ-015 | reconstruction oracle, lane tests, and permitted-ID property test |
| REQ-007–010 | Rx direct/drop/routed, TCP, malformed-length, lane, and round-trip tests |

## 5. Verification and Acceptance

| Gate | Result |
|---|---|
| SysML type-check | `Well-formed!` |
| Mavlink specification audit | AP-1 through AP-9 clear; zero open findings |
| RxFirewall | 12 tests pass; application/GUMBOX coverage complete; 21 verified, 0 errors |
| MavlinkFirewall | 12 tests pass; `initialize` 5/5, `timeTriggered` 24/24, GUMBOX 36/36 functions and 240/240 lines; 14 verified, 0 errors |
| TxFirewall regression | 4 tests pass; 16 verified, 0 errors |
| System proof | 21 verified, 0 errors |
| Image | ZCU102 debug `loader.img` built during W3 with Microkit SDK 2.2.0-dev |
| Manual acceptance | Developer attested on 2026-08-24 that CR-01 was manually tested and verified, closing the planned ZCU102/manual acceptance suite |

The aggregate host runner cannot test or verify the unchanged Ethernet driver without
`SEL4_INCLUDE_DIRS` or `SEL4_PREFIX`; it fails in `sel4-config-data` before driver
code is checked. This environment limitation was recorded during W3 and accepted at
W4 review. The driver AArch64 release build passed during W3.

## 6. Impact Confirmation

### 6.1 Deviations

| Plan prediction | Actual | Explanation |
|---|---|---|
| Handwritten VMM C unchanged | VMM C changed | Four generated filtered queues required explicit VMM consumption APIs; the change is lane-preserving and was included in the successful image/manual test |
| Three waves | Four waves | W4 was added after the developer corrected all four HLR-19 command offsets |
| All component host tests/Verus clean | Driver host gate remains environment-limited | Rx, MAVLink, Tx, and system gates pass; driver requires seL4 SDK includes and passed its target release build in W3 |
| Manual ZCU102 evidence required | Completed by developer attestation | Developer stated CR-01 was manually tested and verified on 2026-08-24 |

### 6.2 Non-impact confirmation

| Artifact/component | Evidence |
|---|---|
| TxFirewall policy and implementation | No CR-01 inbound-policy edit; regression tests pass and 16 Verus obligations verify |
| LowLevelEthernetDriver behavior | No CR-01 application or contract change; target release build passed; host limitation occurs before driver code |
| Outbound path | Architecture and policy unchanged; included in developer manual verification |
| W4 architecture/types/schedule/Rx/VMM | Source scan and scoped diff show W4 changed only MAVLink requirements, predicates, generated policy/attestation, tests, and proof evidence |

## 7. Change Process and Commit History

| Step | Action | Result |
|---|---|---|
| Planning | Audited ChangePlan and revisions | Approved 2026-08-21; offset-correction revision approved 2026-08-24 |
| W1 | Requirements, model, contracts, generation, schedule, system proof | Approved |
| W2 | RxFirewall implementation/tests/coverage/Verus | Approved |
| W3 | MavlinkFirewall, VMM/image integration, system proof, manual acceptance | Approved after developer manual verification |
| W4 | Corrected HLR-19 offsets, regenerated, retested, reverified | Approved |

| Commit | Intent |
|---|---|
| `386007a` | Create CR-01 change plan |
| `fdd8664` | Add CR-01 requirements artifacts |
| `244562a` | Update system model |
| `cba461d` | Update RxFirewall contracts |
| `84398dc` | Add MAVLink architecture/contracts |
| `9df8052` | Generate Microkit artifacts |
| `1764665` | Implement and test RxFirewall |
| `eb73272` | Implement and test MavlinkFirewall |
| `98e391a` | Repair TxFirewall interaction after shared-core updates |
| `d8cb76f` | Integrate filtered queues into VMM |
| `151d0de` | Add/update build tooling |
| `fbf0ee6` | Update schedule tick representation |
| `dc2f21b` | Improve logging behavior |
| `25f0491` | Add experiment results and measurements |
| Working tree, 2026-08-24 | Correct HLR-19 offsets, regenerate, add regression tests, refresh evidence and this report |

## 8. Completion Statement

CR-01 acceptance criteria are satisfied subject to the documented driver host-tooling
limitation. Requirements, contracts, implementation, generated artifacts, tests,
formal proofs, image integration, and developer-attested manual verification are
traceable in this report. The developer approved the completed change and this report
at the distinct ChangeExec.AP2 completion act on 2026-08-24.
