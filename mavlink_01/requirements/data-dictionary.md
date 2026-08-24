# Open Platform Data Dictionary

CR-01 data definitions. All integer lengths are unsigned and measured in bytes.

[Revision, CR-01, 2026-08-24 — corrected HLR-19 command-field offsets from
`action-requests/CR-01-add-mavlink-firewall/updated_reqs.md`.]

| Item | Type / capacity | Valid range | Meaning and invariants |
|---|---|---|---|
| `RawEthernetMessage` | `u8[1600]` | Each byte 0..255 | Existing fixed-capacity raw frame; unchanged. Bytes beyond the meaningful frame length are padding. |
| `EthernetUdpHeader` | `u8[42]` | Exactly 42 meaningful bytes | Ethernet 14 + IPv4 20 (version/IHL `0x45`) + UDP 8. |
| `MavlinkPayload` | `u8[1558]` | 0..1558 meaningful bytes | Begins at MAVLink magic (`0xFE` or `0xFD`); remaining storage is padding. |
| `header_length` | `u16` | Exactly 42 for a routed item | Guards header access and reconstruction. Any other value fails closed. |
| `payload_length` | `u16` | 0..1558 and equal to the complete MAVLink frame length implied by framing fields | Guards payload access and reconstruction. Inconsistency fails closed. |
| `HeaderPayloadPair` | Struct of `EthernetUdpHeader`, `header_length`, `MavlinkPayload`, `payload_length` | All field invariants hold simultaneously | One atomic event preserves header/payload and lane correspondence. |
| `MAVLink magic` | `u8` | v1 `0xFE`; v2 `0xFD` | First meaningful `MavlinkPayload` byte. |
| `MAVLink payload-declared length` | `u8` framing field | 0..255, additionally bounded by complete-frame capacity | Determines required frame length together with version framing and v2 signature flag. |
| `MAVLink message ID` | v1 8-bit / v2 24-bit framing field | 75 `COMMAND_INT`, 76 `COMMAND_LONG` are policy-relevant | Other IDs are not blacklisted by CR-01. |
| `MAVLink command` | On-wire little-endian two-byte command field | 42650 is `MAV_CMD_FLASH_BOOTLOADER` | In `MavlinkPayload` (indexed from magic at byte 0), inspect bytes 33–34 for v1 `COMMAND_INT`, 34–35 for v1 `COMMAND_LONG`, 37–38 for v2 `COMMAND_INT`, and 38–39 for v2 `COMMAND_LONG`. |
| GCS UDP source port | `u16` | 14550 | Required with destination 14562 for MAVLink routing. |
| ArduPilot UDP destination port | `u16` | 14562 | Required with source 14550 for MAVLink routing. |

Lossless reconstruction copies the first `header_length` header bytes followed by the
first `payload_length` MAVLink bytes into `RawEthernetMessage`, without mutation, and
leaves all remaining output capacity in its defined padding state. Total meaningful
length must not exceed 1600.
