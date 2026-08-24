---
title: "ConOps – Open Platform"
version: "1.0-cr01"
date: "2026-08-21"
authors: "Developer and HAMR workflow agent"
status: "Approved — CR-01 manual verification completed 2026-08-24"
security_classification: "Project Internal"
---

# ConOps – Open Platform

## 0. Developer Concept (Verbatim)

From `action-requests/CR-01-add-mavlink-firewall/updated_reqs.md`:

> I want to improve the security posture of this system by adding a protocol specific firewall after the RxFirewall to make sure some blacklisted mavlink messages are rejected.
>
> This means that the RxFirewall will need to determine if incomping packets are mavlink messages or not. This is addressed in the updated requirements. A new component is needed, Mavlink Firewall, which will be written in Rust and verfied. The Mavlink firewall should block MAV_CMD_FLASH_BOOTLOADER commands from Mavlinkv1 and Mavlinkv2 messages.
>
> This is a virtualized UAS system that runs on the ZCU102 and is built on seL4, Microkit, Rust, and HAMR.
>
> There are 5 components in this system: The Low-level ethernet driver, a network RxFirewall, a Mavlink Firewall, a network TxFirewall, and a Virtual Machine Manager (VMM) hosting a Virtual Machine (VM) running Linux and the Ardupilot software.
>
> Data received in the Ethernet device (via the driver) is sent to the RxFirewall and if it passes the policy according to the components requirements, then its destination is determined: if it is bound for the ardupilot ports then it is sent to the Mavlink filter, otherwise it is sent directly to the VMM. Once in the Mavlink Filter, the payload is parsed and if it passes the policy defined in the requirements it can be sent on to the VMM. Once a packet makes it to the VMM, the VMM injects it into the VM through virtio-net.
>
> When Data is transmitted from the VM to the virtio-net interface, the VMM sends it to the TxFirewall and if it passes the policy according to the components requirements, then it is sent on to the Ethernet Driver component and then sent through the device.
>
> All of the components are Rust, except for the VMM, which is C.

Developer clarifications recorded verbatim from the audited CR-01 elicitation:

> The RxFirewall should split the ethernet frame into a header byte array and a payload byte array and pass both into the mavlink filter. Then the mavlink firewall works on the payload. If it allows the message through, then it constructs the two byte arrays back into a raw ethernet frame.
>
> a header containing Ethernet + IPv4 + UDP headers and a payload beginning at the MAVLink magic byte
>
> Drop every malformed message
>
> only framing fields and declared message lengths
>
> all inbound TCP should now be blocked

## 1. Purpose and Scope

The Open Platform protects a virtualized UAS from malformed or prohibited inbound
network traffic while preserving required command, support, and outbound traffic.
CR-01 adds protocol-aware filtering so a ground-control station cannot deliver a
MAVLink bootloader-flash command to ArduPilot.

In scope are Ethernet/IPv4/UDP classification, MAVLink v1/v2 framing and declared
length validation, blacklist enforcement, lossless reconstruction, four-lane event
transport, verification, and ZCU102 hardware testing. MAVLink CRC validation,
MAVLink 2 signature validation, general intrusion detection, and recovery from a
failed component are out of scope.

## 2. System Overview

The system comprises the Low-Level Ethernet Driver (DM-001), RxFirewall (DM-002),
MavlinkFirewall (DM-003), ArduPilot VMM/VM (DM-004), and TxFirewall (DM-005).
Inbound frames enter through the driver. RxFirewall drops invalid/disallowed traffic,
sends permitted non-MAVLink traffic directly to the VMM, and sends eligible
GCS-to-ArduPilot UDP traffic as an atomic header/payload pair to MavlinkFirewall.
MavlinkFirewall drops malformed or blacklisted MAVLink and reconstructs allowed raw
frames for the VMM. The outbound path is unchanged.

Primary objectives are that no blacklisted flash-bootloader command reaches the VMM,
no malformed message produces output, and all allowed traffic remains byte-for-byte
equivalent after reconstruction. The developer is the plan and wave approver; system
integrators and UAS operators consume the verification and hardware evidence.

## 3. Operational Environment

The target is a ZCU102 running seL4 Microkit. Rust components surround a manually
configured C VMM hosting Linux and ArduPilot. External actors are an Ethernet device,
a ground-control station using UDP source port 14550, ArduPilot at UDP destination
port 14562, other permitted network peers, and the hardware-test operator.

The network frame capacity is 1600 bytes. All HAMR connections use four parallel
event-data lanes with capacity one per dispatch. Make invocations use
`SYSTEM_MAKEFILE=custom.mk`. The VMM remains under `hamr/microkit/vmm` and outside
HAMR generation.

The principal security threat is delivery of `MAV_CMD_FLASH_BOOTLOADER` through
MAVLink `COMMAND_INT` or `COMMAND_LONG`, plus parser-confusion attempts using malformed
or inconsistent length metadata. The boundary fails closed.

## 4. Users and Stakeholders

- Ground-control operators produce legitimate MAVLink traffic but do not administer
  the firewall during flight.
- Platform developers approve requirements, plan waves, and review generated evidence.
- System integrators deploy the Microkit image and perform ZCU102 manual tests.
- ArduPilot and network peers are machine actors at the system boundary.

## 5. Operational Concepts and Scenarios

### OPS-001 — Allowed non-MAVLink inbound traffic

The driver receives a frame; RxFirewall validates it and sends allowed ARP or
whitelisted non-ArduPilot UDP directly to the VMM. Success is an identical raw frame
at the VMM. Invalid or TCP input produces no output.

### OPS-002 — Allowed MAVLink command

RxFirewall recognizes GCS-to-ArduPilot IPv4/UDP, emits one atomic item containing the
42-byte Ethernet+IPv4+UDP header and the MAVLink bytes, and emits nothing on its direct
VMM output. MavlinkFirewall validates framing and declared length, confirms that the
message is not blacklisted, reconstructs the original frame, and sends it to the VMM.

### OPS-003 — Blacklisted or malformed MAVLink

MavlinkFirewall emits nothing for a malformed/truncated message or a v1/v2
`COMMAND_INT`/`COMMAND_LONG` carrying `MAV_CMD_FLASH_BOOTLOADER`. CRC and signature
validity do not affect the decision because they are outside scope.

### OPS-004 — Missing or inconsistent paired data

Missing header/payload data, out-of-range lengths, or disagreement among IPv4, UDP,
MAVLink, and transport lengths causes no output. No partial reconstruction occurs.

### OPS-005 — Outbound traffic

The VMM sends a frame to TxFirewall; permitted output continues through the driver.
CR-01 changes neither outbound policy nor its implementation.

## 6. System Functions

| ID | Function | Description | Security relevance |
|---|---|---|---|
| FUNC-1 | Network validation | Validate Ethernet, IPv4, UDP, ARP, lengths, and ports. | High |
| FUNC-2 | Inbound routing | Select direct VMM, MAVLink firewall, or drop; never both. | High |
| FUNC-3 | MAVLink filtering | Validate framing/length and enforce the command blacklist. | Critical |
| FUNC-4 | Reconstruction | Rejoin header and allowed payload without changing bytes. | High |
| FUNC-5 | Outbound filtering | Preserve the existing VMM-to-driver Tx policy. | High |

## 7. Safety and Security Operational Concepts

The system fails closed: output requires complete, consistent input and a positive
allow decision. It does not attempt fail-operational bypass. Defense in depth is
provided by a network-policy stage followed by a protocol-specific stage. Tests and
formal contracts cover malformed lengths, truncation, lane isolation, route
exclusivity, blacklist variants, and absence of output.

## 8. Impacts and Transition

Deployment proceeds in three reviewed waves: requirements/model/contracts/scaffold,
RxFirewall implementation, and MavlinkFirewall plus whole-system/hardware validation.
The final image is accepted only after whole-system tests, Verus/system proofs, and
manual ZCU102 traffic tests pass. LowLevelEthernetDriver, TxFirewall, and handwritten
VMM C sources remain functionally unchanged.

## 9. Assumptions, Constraints, and Open Issues

Constraints:

1. Raw frames are fixed at 1600 bytes.
2. The routed header is exactly 42 bytes: Ethernet 14, IPv4 without options 20, UDP 8.
3. MAVLink payload capacity is 1558 bytes and begins at the MAVLink magic byte.
4. MavlinkFirewall is periodic at 1000 ms with 300 ms compute time and 1 MiB stack.
5. Capacity is one frame per lane per dispatch; schedule ordering is the only latency
   requirement.
6. CRC and MAVLink 2 signature verification are excluded.

Open issue: the plan baseline must remain pinned and reconciled before ChangeExec
continues beyond its drift checks.

## 10. References and Traceability

- CR-01 sketch: `action-requests/CR-01-add-mavlink-firewall/updated_reqs.md`
- Approved plan: `action-requests/CR-01-add-mavlink-firewall/change-plan.md`
- System and component requirements in this directory

## Appendix A: Domain Model

| ID | Type | Name | Definition | Relationships |
|---|---|---|---|---|
| DM-001 | Entity | Low-Level Ethernet Driver | ZCU102 Ethernet boundary component. | feeds DM-002; consumes DM-005 output |
| DM-002 | Entity | RxFirewall | Network-policy validator and exclusive inbound router. | direct to DM-004 or paired data to DM-003 |
| DM-003 | Entity | MavlinkFirewall | MAVLink framing/length and blacklist enforcement stage. | reconstructs allowed frames for DM-004 |
| DM-004 | Entity | ArduPilot VMM/VM | C VMM and Linux/ArduPilot workload. | receives inbound; emits outbound to DM-005 |
| DM-005 | Entity | TxFirewall | Existing outbound network-policy filter. | sends permitted frames to DM-001 |
| DM-006 | Data | HeaderPayloadPair | Atomic 42-byte header plus sized MAVLink byte array. | produced by DM-002; consumed by DM-003 |
| DM-007 | Condition | FailClosed | No output unless complete, consistent input is positively allowed. | constrains DM-002 and DM-003 |
