# Open Platform Component Requirements

CR-01 decomposition of `requirements/requirements.md`.

[Revision, CR-01, 2026-08-24 — corrected HLR-19 command-field offsets from
`action-requests/CR-01-add-mavlink-firewall/updated_reqs.md`.]

## Glossary

| Term | Definition |
|---|---|
| Header | Exactly 42 bytes: Ethernet (14), IPv4 without options (20), and UDP (8). |
| MAVLink bytes | Sized byte array beginning at v1/v2 magic, capacity 1558. |
| Paired input | One atomic event containing header bytes, header length, MAVLink bytes, and MAVLink length. |
| Well-formed MAVLink | Supported magic and framing fields with a complete declared length; CRC/signature validity is not checked. |
| Fail closed | Emit no output unless complete, consistent input is positively allowed. |

## RxFirewall

| ID | Traces to | Requirement |
|---|---|---|
| RX-001 | REQ-005 | For each lane, copy permitted well-formed ARP unchanged to the direct VMM output. |
| RX-002 | REQ-006 | For each lane, copy permitted non-ArduPilot IPv4/UDP unchanged to the direct VMM output. |
| RX-003 | REQ-007, REQ-008 | For each lane, route source 14550/destination 14562 UDP as one paired header/MAVLink item to MavlinkFirewall. |
| RX-004 | REQ-009 | Produce no output for inbound TCP. `RC_INSPECTA_00-HLR-6` is retired. |
| RX-005 | REQ-010 | Never emit the same input on both direct and MAVLink outputs. |
| RX-006 | REQ-010, REQ-021 | Produce no output for malformed, disallowed, missing, truncated, or inconsistent input. |
| RX-007 | REQ-004 | Preserve lane identity and pair correspondence without cross-dispatch combination. |

## MavlinkFirewall

| ID | Traces to | Requirement |
|---|---|---|
| MAV-001 | REQ-011 | Recognize v1 `0xFE` and v2 `0xFD` framing and require all bytes implied by the declared payload length and framing flags. |
| MAV-002 | REQ-012, REQ-017, REQ-021 | Emit no output for malformed, truncated, oversized, missing, unpaired, or length-inconsistent input. |
| MAV-003 | REQ-013 | Drop message ID 75 when its little-endian command is 42650 at `MavlinkPayload` bytes 33–34 for v1 or 37–38 for v2. |
| MAV-004 | REQ-014 | Drop message ID 76 when its little-endian command is 42650 at `MavlinkPayload` bytes 34–35 for v1 or 38–39 for v2. |
| MAV-005 | REQ-015 | For each well-formed non-blacklisted input, concatenate the recorded header and MAVLink bytes into an equivalent `RawEthernetMessage` and emit it on the corresponding lane. |
| MAV-006 | REQ-016 | Do not reject solely because CRC or MAVLink 2 signature bytes are invalid. |
| MAV-007 | REQ-004 | Preserve lane identity and consume header/payload atomically. |

## LowLevelEthernetDriver, TxFirewall, and VMM

| ID | Traces to | Requirement |
|---|---|---|
| NI-001 | REQ-025 | LowLevelEthernetDriver interfaces, contracts, and implementation remain unchanged. |
| NI-002 | REQ-025 | TxFirewall interfaces, policy, contracts, and implementation remain unchanged. |
| NI-003 | REQ-002, REQ-025 | Handwritten VMM C behavior remains unchanged and receives reconstructed existing raw-frame data. |

## Integration invariants

| ID | Traces to | Requirement |
|---|---|---|
| INT-001 | REQ-010 | An inbound frame is dropped, sent direct, or sent through MavlinkFirewall; the alternatives are mutually exclusive. |
| INT-002 | REQ-013, REQ-014 | No blacklisted MAVLink command is present at a VMM inbound port. |
| INT-003 | REQ-015 | Every MavlinkFirewall output equals the concatenation of the corresponding input header and declared MAVLink bytes. |
| INT-004 | REQ-020 | The static schedule orders Driver/RxFirewall before MavlinkFirewall/VMM consumption as required by event propagation. |
