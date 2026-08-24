# Open Platform System Requirements

Version 1.0-cr01 — 2026-08-21. All new or revised requirements trace to
`CR-01-add-mavlink-firewall`.

[Acceptance record, CR-01, 2026-08-24 — the developer attested that CR-01 was
manually tested and verified, satisfying the planned REQ-023 manual gate.]

## System boundary and architecture

| ID | Requirement | Verification |
|---|---|---|
| REQ-001 | The system shall run on ZCU102 using seL4 Microkit with Rust security components and a C VMM hosting Linux/ArduPilot. | Model and deployment inspection |
| REQ-002 | The inbound path shall be Driver → RxFirewall → either VMM or MavlinkFirewall → VMM; the outbound VMM → TxFirewall → Driver path shall remain unchanged. | Model connection and generated-system inspection |
| REQ-003 | Each logical connection shall provide four event-data lanes, each accepting at most one item per 1000 ms dispatch. | Model inspection and four-lane tests |
| REQ-004 | RxFirewall and MavlinkFirewall shall route corresponding header and payload bytes atomically so data from different inputs or dispatches cannot be combined. | Contract, integration, and lane-isolation tests |

## Inbound classification and routing

| ID | Requirement | Verification |
|---|---|---|
| REQ-005 | RxFirewall shall forward a well-formed permitted ARP frame unchanged to the VMM path. | Component tests and contract |
| REQ-006 | RxFirewall shall forward a well-formed IPv4/UDP frame unchanged to the VMM path when its destination port is whitelisted and it is not GCS-to-ArduPilot traffic. | Component tests and contract |
| REQ-007 | RxFirewall shall route a well-formed IPv4/UDP frame to MavlinkFirewall only when source port is 14550 and destination port is 14562. | Component tests and integration proof |
| REQ-008 | For REQ-007, RxFirewall shall produce a 42-byte header containing Ethernet, IPv4-without-options, and UDP headers and a payload beginning at the MAVLink magic byte, with lengths sufficient for lossless reconstruction. | Component tests and contract |
| REQ-009 | RxFirewall shall not forward any inbound TCP frame. | Component tests and contract |
| REQ-010 | RxFirewall shall emit an accepted frame on exactly one of the direct-VMM or MavlinkFirewall paths and shall emit nothing for all other or missing input. | Contract, integration proof, negative tests |

## MAVLink policy

| ID | Requirement | Verification |
|---|---|---|
| REQ-011 | MavlinkFirewall shall accept MAVLink v1 magic `0xFE` and v2 magic `0xFD` only when framing fields and declared message length are complete and mutually consistent with transport metadata. | Parser unit/property tests and contract |
| REQ-012 | MavlinkFirewall shall drop every malformed, truncated, missing, oversized, or length-inconsistent input and emit no partial frame. | Negative/boundary tests and contract |
| REQ-013 | MavlinkFirewall shall drop MAVLink v1 and v2 `COMMAND_INT` (message ID 75) carrying `MAV_CMD_FLASH_BOOTLOADER` (42650). | Four blacklist-family tests and contract |
| REQ-014 | MavlinkFirewall shall drop MAVLink v1 and v2 `COMMAND_LONG` (message ID 76) carrying `MAV_CMD_FLASH_BOOTLOADER` (42650). | Four blacklist-family tests and contract |
| REQ-015 | MavlinkFirewall shall reconstruct and forward a byte-for-byte equivalent raw Ethernet frame for every well-formed, non-blacklisted input. | Round-trip property tests and contract |
| REQ-016 | MAVLink CRC validation and MAVLink 2 signature validation shall not be prerequisites for forwarding under CR-01. | Contract and tests with arbitrary CRC/signature bytes |
| REQ-017 | MavlinkFirewall shall emit no output when no complete paired input is available. | Empty/missing input tests and contract |

## Data, timing, and failure behavior

| ID | Requirement | Verification |
|---|---|---|
| REQ-018 | Raw Ethernet capacity shall remain 1600 bytes; routed header capacity shall be 42 bytes and MAVLink byte-array capacity shall be 1558 bytes. | Data-model type check and generated-size inspection |
| REQ-019 | MavlinkFirewall shall be periodic at 1000 ms, have 300 ms compute-execution time, and use a 1 MiB stack. | Model and schedule inspection |
| REQ-020 | RxFirewall shall execute before MavlinkFirewall in the static schedule; no tighter latency requirement applies. | Schedule inspection |
| REQ-021 | RxFirewall and MavlinkFirewall shall fail closed on parsing, validation, pairing, or length errors by producing no output. | Contract, fault-oriented tests, hardware negatives |

## Verification and deployment

| ID | Requirement | Verification |
|---|---|---|
| REQ-022 | Changed application logic and GUMBOX oracles shall achieve full branch coverage, and every component plus system-proof crate shall verify. | Coverage, Verus, and proof reports |
| REQ-023 | Manual ZCU102 testing shall demonstrate allowed v1/v2 traffic, all four blacklist variants, malformed/truncated inputs, inbound TCP rejection, direct non-MAVLink traffic, all four lanes, and unchanged outbound traffic. | Recorded hardware procedure, captures, and results |
| REQ-024 | Build commands shall use `SYSTEM_MAKEFILE=custom.mk`. | Build log inspection |
| REQ-025 | LowLevelEthernetDriver, TxFirewall, and handwritten VMM C behavior shall remain unchanged. | Scoped diffs and whole-system regression evidence |

## Retired requirements

- `RC_INSPECTA_00-HLR-6`, which allowed whitelisted inbound TCP, is retired by
  CR-01 and is not renumbered or reused.
