# Change Plan – CR-01 Add MAVLink Firewall

| Field | Value |
|---|---|
| **Change ID** | CR-01 |
| **Title** | Add an inbound MAVLink protocol firewall |
| **Status** | Executed |
| **Approved by / date** | Developer / 2026-08-24 (offset-correction revision; original revision approved 2026-08-21) |
| **Target project** | `mavlink_01` / `open_platform` |
| **Baseline** | `12d8c412c97450f55b8fa6933714ee1d30c7ded8`; surveyed 2026-08-21 |
| **Sketch (provenance)** | `updated_reqs.md` |
| **Profile** | audited |

## 1. Change Summary

Add a Rust `MavlinkFirewall` between inbound network policy enforcement and the
ArduPilot VMM. `RxFirewall` will continue forwarding permitted non-MAVLink traffic
directly to the VMM, route UDP traffic from GCS port 14550 to ArduPilot port 14562
to the new firewall as paired header/payload data, and block all inbound TCP. The
new firewall will validate MAVLink v1/v2 framing and declared message length, drop
malformed messages and `MAV_CMD_FLASH_BOOTLOADER` in `COMMAND_INT` or
`COMMAND_LONG`, and reconstruct permitted raw Ethernet frames for the VMM.

CRC validation and MAVLink 2 signature verification are excluded. No implementation,
model-port, contract, or schedule change is planned for `LowLevelEthernetDriver` or
`TxFirewall`.

## 2. Sketch Provenance and Clarifications

- Sketch: `updated_reqs.md` — archived verbatim and not edited
  (`change-development.md` §2).
- Clarifications obtained from the developer on 2026-08-21:
  1. The current committed state at `12d8c412…` is the intended baseline.
  2. Use separate review/test/verify increments; the developer approves the plan.
  3. Add manual hardware testing and verify the whole system, including system proofs.
  4. Update ConOps, SysReqs, CompReqs, and DataDict; do not change
     `LowLevelEthernetDriver` or `TxFirewall`.
  5. Include per-commit detail in the final change report.
  6. `RxFirewall` splits eligible Ethernet/IPv4/UDP input into a header containing
     Ethernet, IPv4, and UDP headers and a payload beginning at the MAVLink magic byte.
     `MavlinkFirewall` reconstructs the raw Ethernet frame after allowing the payload.
  7. Drop every malformed MAVLink message. Well-formedness covers framing fields and
     declared message length only, not CRC or MAVLink 2 signatures.
  8. Remove the prior inbound TCP allowance; all inbound TCP is blocked.
- Developer correction received through `updated_reqs.md` on 2026-08-24:
  HLR-19 command-field offsets are v1 `COMMAND_INT` bytes 33–34, v1
  `COMMAND_LONG` bytes 34–35, v2 `COMMAND_INT` bytes 37–38, and v2
  `COMMAND_LONG` bytes 38–39, all relative to the MAVLink payload transported in
  `HeaderPayloadPair.payload`. This supersedes the four offsets in the originally
  approved plan and requires contract, generated-policy, implementation test, and
  proof updates before CR-01 can complete.
- No rapid-profile assumptions were applied.

## 3. Baseline (§3)

- Workflow status before this run had no completed workflow rows.
- The model defines four components: `LowLevelEthernetDriver`, `RxFirewall`,
  `TxFirewall`, and `ArduPilot` (the VMM-facing thread/process). Four parallel event
  data paths implement the queue-depth workaround.
- `RxFirewall` currently has four `RawEthernetMessage` inputs and four same-type
  outputs connected directly to `ArduPilot`. Its GUMBO contracts and Rust application
  allow valid ARP plus whitelisted TCP/UDP and otherwise suppress output.
- `TxFirewall`, `LowLevelEthernetDriver`, and their generated Rust crates exist.
  There is no `MavlinkFirewall` model element, contract, generated crate, or schedule
  domain.
- The data model has a fixed-size `RawEthernetMessage` byte array and a
  `SizedEthernetMessage_Impl`; it has no paired, sized header/payload transport type.
- `microkit.schedule.xml` is hand-maintained and currently schedules the VMM,
  Tx firewall, Ethernet driver, and Rx firewall monitor domains.
- No project-local test, coverage, Verus, integration-check, or system-proof report
  was found in `reports/`; only workflow status was present.
- Baseline reproducibility warning: the project contents surveyed here are untracked
  relative to the enclosing repository, so commit `12d8c412…` does not itself pin
  them. Before ChangeExec, commit the intended baseline or record an equivalent
  immutable snapshot and update this plan's baseline through ChangePlan.4–.6.
  Generated `hamr/microkit/build/` content is excluded from the planning baseline.

## 4. Consistency Findings (§3)

| # | Finding | Class | Resolution |
|---|---|---|---|
| 1 | Baseline Rx behavior and contracts allow whitelisted TCP, while the revised policy omits HLR-6. | impact | Developer confirmed all inbound TCP is now blocked; revise Rx requirements, contracts, implementation, and tests in W1/W2. |
| 2 | The baseline has one raw-frame Rx output per lane, but MAVLink routing requires both a direct VMM path and a filtered path. | impact | Add direct-to-VMM output plus a MAVLink-bound paired transport per lane; rewire the inbound architecture in W1. |
| 3 | Independent header and payload events could be mismatched across dispatches. | impact | Model each lane as one event carrying a struct with sized header and payload byte arrays, preserving atomic correspondence while passing both arrays. |
| 4 | “Ethernet payload” would normally include IP/UDP headers, conflicting with MAVLink-relative offsets. | note | Developer clarified that the header includes Ethernet + IPv4 + UDP and the payload begins at the MAVLink magic byte. |
| 5 | HLR-22 did not define MAVLink well-formedness or malformed behavior. | note | Developer defined framing-fields plus declared-length validation; malformed input is dropped; CRC/signatures are excluded. |
| 6 | Adding a scheduled thread without a schedule slot would leave deployment incomplete. | impact | Add and validate a `MavlinkFirewall` monitor-domain slot in W1 via SysSchedDef. |
| 7 | The sketch's MAVLink field offsets and command encoding must be implemented consistently for v1/v2 and both command message IDs. | impact | Encode the sketch rules in contracts and boundary tests before implementation; include truncation cases for every accessed byte. |
| 8 | The 2026-08-24 `updated_reqs.md` correction moves all four HLR-19 command fields by 24–26 bytes; the current GUMBO library, generated Rust policy, and tests still use the superseded offsets. | impact | Add W4 to revise the source GUMBO predicates, regenerate derived policy/proof artifacts, update MAVLink firewall tests, and rerun component plus whole-system verification. No data type, port, connection, schedule, RxFirewall, TxFirewall, driver, or VMM behavior changes are required. |

No unresolved blocking inconsistency remains.

## 5. Impact Analysis (§4)

### 5.1 Impacted

| Artifact / element | Impact | Addressed in |
|---|---|---|
| ConOps, SysReqs, CompReqs | Revise inbound architecture, TCP policy, routing, MAVLink rejection/well-formedness, and provenance traceability. | W1 |
| DataDict / `open_platform_Data_Model.sysml` | Add sized byte-array fields and an atomic header/payload transport struct; document bounds and reconstruction invariants. | W1 |
| `RxFirewall` model and wrapper | Add per-lane direct VMM and MAVLink-part outputs; update connections and routing contracts. | W1 |
| `MavlinkFirewall` model and wrapper | Add Rust thread/process, four paired inputs, four raw-frame outputs, and VMM connections. | W1 |
| Rx and MAVLink GUMBO contracts | Specify route exclusivity, no-output cases, framing/length validity, blacklist rejection, permitted reconstruction, and lane correspondence. | W1 |
| Integration constraints/system specs | Prove each accepted inbound class reaches exactly the intended path and disallowed traffic cannot reach VMM. | W1, W3 |
| Generated code/data/queue artifacts | Generate new types, ports, bridge APIs, monitor code, Mavlink crate, and rewoven Rx regions. | W1 |
| Static schedule/deployment | Add the Mavlink monitor domain and retain valid timing/domain coverage. | W1 |
| Rx Rust implementation and tests | Split/route frames, remove TCP allowance, preserve permitted direct traffic, and test all routing branches. | W2 |
| Mavlink Rust implementation and tests | Parse v1/v2 framing and length, reject malformed/blacklisted commands, reconstruct allowed frames, and cover boundary cases. | W3 |
| HLR-19 command-offset policy correction | Revise the four source GUMBO predicates to bytes 33–34, 34–35, 37–38, and 38–39; regenerate derived Rust/specification artifacts; update positive and near-miss tests so the old offsets no longer trigger a drop. | W4 |
| Whole-system verification and hardware evidence | Run all component tests/coverage, all Verus crates and system proofs, then exercise the ZCU102/Microkit/VMM path manually. | W3/final pass |
| Change report | Add predicted-vs-actual impact, non-impact evidence, and per-commit details. | ChangeExec.5 |

### 5.2 Non-Impact Argument

| Untouched artifact / component | Why unaffected |
|---|---|
| `LowLevelEthernetDriver` model, contracts, and implementation | Its raw receive outputs and sized transmit inputs remain the system boundary; the new routing is downstream of its existing Rx ports. Regeneration diffs must confirm its interfaces and editable code are unchanged. |
| `TxFirewall` model, contracts, and implementation | Only the inbound path changes; the VMM-to-TxFirewall-to-driver path and data types remain unchanged. Regeneration diffs and unchanged tests/Verus results provide evidence. |
| VMM hand-written C implementation | The filtered path reconstructs the existing `RawEthernetMessage` consumed by the VMM. Only model wiring/generated glue may change; no `hamr/microkit/vmm` source edit is planned. |
| Outbound policy and Ethernet driver behavior | Neither depends on inbound MAVLink classification. Whole-system regression tests and hardware traffic confirm separation. |
| Existing raw/sized Ethernet type semantics | New transport types compose existing bytes without changing the public raw-frame or sized-transmit representations. |
| Architecture, transport types, ports, connections, and schedule for the 2026-08-24 correction | The correction changes only four byte indices inside the existing HLR-19 predicate; framing, message transport, component deployment, and timing are unchanged. |
| `RxFirewall` application and contracts | RxFirewall delivers the same atomic header/payload pair and does not inspect the MAVLink command field; the corrected indices are consumed only by MavlinkFirewall policy. |

## 6. Waves (§5)

| Wave | Intent | Invocations | Expected artifact deltas | Verification gate |
|---|---|---|---|---|
| W1 | Establish requirements, types, architecture, contracts, generated scaffolding, and scheduling. | `SysPlanAndReq` (delta); `SysModeling` (delta); `CompGUMBOSpec(component=RxFirewall)`; `CompGUMBOSpec(component=MavlinkFirewall)`; `SysGUMBOIntegrationCheck`; `CodeGen`; `SysSchedDef`; `SysGUMBOSysSpecCheck` | All requirements-level docs; SysML data/software/system files; affected GUMBO; generated data/queue/bridge/Mavlink files; schedule slot/system proofs. | Requirements trace the CR; SysML tipe clean; integration checks non-vacuous and passing; generated scaffold builds; schedule covers the new domain; system VCs generated and discharged. |
| W2 | Implement the revised RxFirewall routing as a separately reviewed increment. | `CompDev(component=seL4_RxFirewall_RxFirewall)` | Rx application logic, tests/generators/oracles, and verification evidence only; rewoven generated regions already established in W1. | Full Rx application/GUMBOX branch coverage and Verus clean; tests show TCP drop, direct VMM routing, MAVLink split routing, malformed/truncated network drop, lane isolation, and no dual-route output. |
| W3 | Implement MAVLink filtering and close whole-system and hardware verification. | `CompDev(component=seL4_MavlinkFirewall_MavlinkFirewall)`; `SysGUMBOSysSpecCheck`; `/test-components`; `/verify` | Mavlink application logic, parser helpers, tests/oracles, refreshed system proof and aggregate reports; no driver/Tx implementation deltas. | Full Mavlink application/GUMBOX branch coverage; Verus clean for every crate; system proofs pass; manual ZCU102 test demonstrates allowed v1/v2 traffic passes, all four flash-bootloader variants and malformed inputs drop, non-MAVLink direct traffic passes, TCP drops, and outbound traffic remains functional. |
| W4 | Correct the four HLR-19 command-field offsets supplied on 2026-08-24 and re-close the affected CR-01 evidence. | `CompGUMBOSpec(component=MavlinkFirewall)` (delta); `CodeGen`; `CompDev(component=seL4_MavlinkFirewall_MavlinkFirewall)`; `SysGUMBOSysSpecCheck`; `/test-components`; `/verify` | `GumboLib.sysml`; generated `GumboLib` and woven GUMBOX/system-proof artifacts; MAVLink firewall fixtures and specification-audit tests; refreshed verification evidence and CR report. | SysML tipe clean; contract audit has no unresolved findings; tests prove all four corrected offsets drop and all four superseded offsets are near-miss allows; application/GUMBOX coverage remains complete; MAVLink and system Verus proofs pass; aggregate component tests and verification pass. |

The ordering creates a type-correct and contract-checked architecture before either
application implementation is reviewed. Rx routing is then isolated from MAVLink
policy implementation, and W3 closes with whole-system evidence. Each wave ends at
the audited `ChangeExec.AP1` review gate.

All Makefile invocations during execution must be prefixed with
`SYSTEM_MAKEFILE=custom.mk` as required by the sketch.

## 7. Back-Propagation Plan (§7)

| Document | Update | When |
|---|---|---|
| ConOps | Add a dated CR-01 revision describing five components, split inbound routing, reconstruction, malformed/blacklisted drop, and TCP removal; update operational scenarios/domain model without rewriting original provenance. | W1 |
| SysReqs | Add/revise stable requirements for inbound path isolation, MAVLink filtering, whole-system behavior, and hardware acceptance. | W1 |
| CompReqs | Revise Rx HLR-5/13/15/17, retire HLR-6 without reusing its ID, add/clarify HLR-18/19/21/22, and trace each to CR-01; record the corrected HLR-19 byte indices without changing REQ-013/REQ-014 or MAV-003/MAV-004 intent. Preserve Tx requirements unchanged. | W1, W4 |
| DataDict | Define header/payload arrays, explicit lengths/bounds, atomic pairing, MAVLink-relative indexing, and lossless raw-frame reconstruction; record the four corrected command-field locations. | W1, W4 |
| Consolidated manual requirements | Reconcile `requirements/manual_reqs.md` with the approved requirements artifacts and cite CR-01. | W1 / ChangeExec.3 sweep |

## 8. Risks and Open Questions

1. Fixed-size paired messages may increase generated queue/shared-memory footprint —
   select bounded array sizes from Ethernet/IPv4/UDP limits and check Microkit memory.
2. Header parsing must derive the MAVLink start safely from IPv4 IHL and UDP framing;
   the current policy requires IPv4 with no options, but tests must prevent offset and
   truncation errors.
3. The corrected v1/v2 command offsets and little-endian byte order are
   security-critical; contract examples and boundary tests must lock down both the
   corrected offsets and near misses at the superseded offsets.
4. MAVLink CRC/signature checks are explicitly out of scope, so a correctly framed
   message with invalid authenticity/integrity metadata may pass unless blacklisted.
5. Manual hardware testing depends on ZCU102, seL4/Microkit images, VM/ArduPilot, and
   traffic-generation access; record environment, commands, captures, and results.
6. The baseline commit does not currently pin the surveyed untracked project content;
   execution must not begin until baseline provenance is made immutable and the plan
   is reconciled.

No reviewer decision remains open in this draft.

## 9. Acceptance Criteria and Report Obligations (§8)

- Requirements and data definitions incorporate every clarification above with stable
  IDs and CR-01 provenance.
- SysML type-checks; GUMBO integration checks are non-vacuous and pass; system proofs
  generate and discharge.
- RxFirewall sends each allowed input to exactly one destination, blocks inbound TCP,
  and atomically emits header/payload parts for qualifying MAVLink UDP traffic.
- MavlinkFirewall drops malformed v1/v2 messages and every specified
  `MAV_CMD_FLASH_BOOTLOADER` `COMMAND_INT`/`COMMAND_LONG`, and losslessly reconstructs
  every well-formed non-blacklisted raw frame.
- HLR-19 uses exactly v1 `COMMAND_INT` bytes 33–34, v1 `COMMAND_LONG` bytes 34–35,
  v2 `COMMAND_INT` bytes 37–38, and v2 `COMMAND_LONG` bytes 38–39; regression tests
  demonstrate that placing 42650 only at the four superseded offsets does not cause
  a blacklist drop.
- Both changed components achieve full application/GUMBOX branch coverage and Verus
  verification; the whole-system test and verification passes are clean.
- Manual ZCU102/Microkit/VMM testing records positive, negative, malformed, four-lane,
  TCP-drop, and outbound-regression evidence.
- `LowLevelEthernetDriver`, `TxFirewall`, and hand-written VMM C sources have no
  functional changes; generated-diff review and regression evidence substantiate the
  non-impact claims.
- Every Makefile command uses `SYSTEM_MAKEFILE=custom.mk`.
- Change report: `reports/CR-01-add-mavlink-firewall.md`, including the standard
  sections, predicted-vs-actual deviations, non-impact evidence, and a per-commit
  table mapping commit hashes to intent, artifact deltas, and verification evidence.

## 10. Review Record

No open reviewer decisions are pre-registered. All blocking consistency questions
were resolved by the developer on 2026-08-21.

| ID | Item (ref) | Decision | Rationale | Decided by | Date |
|---|---|---|---|---|---|
| — | None | — | — | — | — |

The original revision was approved by the developer at the distinct ChangePlan.AP1
approval act on 2026-08-21. The developer approved the material offset-correction
revision at the distinct ChangePlan.AP1 re-approval act on 2026-08-24.
