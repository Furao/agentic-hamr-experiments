# Architecture

This is a virtualized UAS system that runs on the ZCU102 and is built on seL4,
Microkit, Rust, and HAMR. CR-01 adds a dedicated MAVLink firewall to the inbound
path.

There are five components: the low-level Ethernet driver, RxFirewall,
MavlinkFirewall, TxFirewall, and a Virtual Machine Manager (VMM) hosting Linux
and ArduPilot. The driver sends inbound frames to RxFirewall. RxFirewall sends
ordinary allowed traffic directly to the VMM, but splits candidate MAVLink UDP
frames into an Ethernet+IPv4+UDP header and a MAVLink payload and sends the pair
to MavlinkFirewall. MavlinkFirewall drops malformed and prohibited messages and
reconstructs allowed messages before sending them to the VMM.

Outbound traffic continues through the unchanged VMM, TxFirewall, and Ethernet
driver path. All components are Rust except the C VMM.

# Other Notes
All makefile commands are to be prepended with `SYSTEM_MAKEFILE=custom.mk `.

The VMM is manually configured outside of HAMR and lives in the `hamr/microkit/vmm` directory.

All connections between components have 4 separate corresponding input and output ports. This is a workaround to address that HAMR does not support a queue size larger than 1.

# RxFirewall requirements
## Rx_firewall: Copy through any ARP frame (RC_INSPECTA_00-HLR-5)
The RX firewall shall copy a frame from an input port to its output port if that frame has a wellformed ethheader, the ethernet type is ARP, and the ARP packet is wellformed.

- An ethernet header is wellformed if the ethernet type is valid and the destination
address is valid.
  - The ethernet type is valid if bytes 12-13 of the frame are 0x0800 or 0x0806 or 0x86DD.
  - The destination address is valid if bytes 0-5 of the frame are not 0x0000000000.
- An ethernet type is ARP if bytes 12-13 of the frame are 0x0806.
- An ARP packet is wellformed if the ARP Operation is valid and the ARP hardware type
is valid and the ARP protocol type is valid.
  - The ARP Operation is valid if bytes 20-21 of the frame are 0x0001 or 0x0002.
  - The ARP hardware type is valid if bytes 14-15 of the frame are 0x0001.
  - The ARP protocol type is valid if bytes 16-17 of the frame are 0x0800 or 0x86DD.

## RxFirewall: Block all inbound TCP (CR-01, REQ-009)

RxFirewall shall drop every inbound IPv4 TCP frame. The retired HLR-6 TCP
whitelist is no longer part of the inbound policy.

## RxFirewall: Handle allowed UDP frames (RC_INSPECTA_00-HLR-13, CR-01)

RxFirewall shall accept only a 1600-byte raw frame with a well-formed Ethernet
II, IPv4-without-options, and UDP framing structure whose declared IPv4 and UDP
lengths are mutually consistent and within the frame capacity.

- An ethernet header is wellformed if the ethernet type is valid and the destination address is valid.
  - The ethernet type is valid if bytes 12-13 of the frame are 0x0800 or 0x0806 or 0x86DD.
  - The destination address is valid if bytes 0-5 of the frame are not 0x0000000000.
- An IPv4 packet is well formed when its version/IHL byte is `0x45`, its
  protocol byte is UDP (`0x11`), and its declared length is at least 28 bytes
  and no more than the 1586-byte IPv4 capacity of the raw frame.
- A UDP segment is well formed when its declared length is at least 8 bytes and
  equals the IPv4 declared length minus the 20-byte IPv4 header.
- An IPv4 packet uses the UDP protocol if byte 23 of the frame is 0x11.
- UDP port 68 remains a direct-pass port.
- Traffic from source port 14550 to destination port 14562 is routed to
  MavlinkFirewall rather than directly to the VMM.

## RxFirewall: Split MAVLink traffic (RC_INSPECTA_00-HLR-18, CR-01)

For each MAVLink-routed frame, RxFirewall shall atomically emit a
`HeaderPayloadPair` consisting of exactly 42 bytes of Ethernet+IPv4+UDP header
and a payload beginning at the MAVLink magic byte. The payload has capacity
1558 bytes and carries an explicit declared payload length. The pair shall be a
byte-for-byte split of the original frame.

## Rx_firewall: Do not copy disallowed frame (RC_INSPECTA_00-HLR-15)))
The RX firewall shall not copy any frame originatingfrom an input port to its output port if it does not match a valid frame as defined in the other HLRs.

## Rx_firewall: No output on empty input (RC_INSPECTA_00-HLR-17)))
The RX firewall shall not place any data in an output port when its corresponding input port does not have any data available.

# MavlinkFirewall requirements (CR-01)

## Drop prohibited commands (RC_INSPECTA_00-HLR-19, REQ-013 and REQ-014)

MavlinkFirewall shall drop MAVLink v1 and v2 `COMMAND_INT` and `COMMAND_LONG`
messages whose command field is `MAV_CMD_FLASH_BOOTLOADER` (42650).

## Drop malformed messages (RC_INSPECTA_00-HLR-21, REQ-012, REQ-017, and REQ-021)

MavlinkFirewall shall fail closed for every malformed message. Validation covers
MAVLink framing fields and declared message lengths only; CRC and signature
cryptographic validity are not checked. No input event produces no output event.

## Reconstruct allowed messages (RC_INSPECTA_00-HLR-22, REQ-015)

When a message is framing-valid and is not prohibited, MavlinkFirewall shall
reconstruct the 42-byte header and 1558-byte payload arrays into the original
1600-byte raw Ethernet frame and emit it on the corresponding lane. Each lane
accepts at most one frame per dispatch.

MavlinkFirewall is periodic at 1000 ms, has 300 ms compute-execution time, uses
a 1 MiB stack, and executes after RxFirewall in the static schedule.

# TX_Firewall

## Tx_firewall: Copy through any ARP frame (RC_INSPECTA_00-HLR-7)))
The TX firewall shall copy a frame from an input port to its output port's message if that frame has a wellformed ethheader, the ethernet type is ARP, and the ARP packet is wellformed. A size of 64 is provided in the output port's size.

- An ethernet header is wellformed if the ethernet type is valid and the destination address is valid.
  - The ethernet type is valid if bytes 12-13 of the frame are 0x0800 or 0x0806 or 0x86DD.
  - The destination address is valid if bytes 0-5 of the frame are not 0x0000000000.
- An ethernet type is ARP if bytes 12-13 of the frame are 0x0806.
- An ARP packet is wellformed if the ARP Operation is valid and the ARP hardware type is valid and the ARP protocol type is valid.
  - The ARP Operation is valid if bytes 20-21 of the frame are 0x0001 or 0x0002.
  - The ARP hardware type is valid if bytes 14-15 of the frame are 0x0001.
  - The ARP protocol type is valid if bytes 16-17 of the frame are 0x0800 or 0x86DD.

## Tx_firewall: Copy through any IPv4 frame (RC_INSPECTA_00-HLR-12)))
The TX firewall shall copy a frame from an input port to its output port's message if that frame has a wellformed ethheader, the ethernet type is IPv4, and the IPv4 packet is wellformed. The sum of the total size provided by the IPv4 header and the 14 bytes of the ethernet header is provided in the output port's size.

- An ethernet header is wellformed if the ethernet type is valid and the destination address is valid.
  - The ethernet type is valid if bytes 12-13 of the frame are 0x0800 or 0x0806 or 0x86DD.
  - The destination address is valid if bytes 0-5 of the frame are not 0x0000000000.
- An ethernet type is IPv4 if bytes 12-13 of the frame are 0x0800.
- An IPv4 packet is wellformed if the IPv4 protocol is valid, the IHL indicates no IPv4 options in the header, and the IPv4 length is valid.
  - The IPv4 protocol is valid if byte 23 of the frame is 0x00 or 0x01 or 0x02 or 0x06 or 0x11 or 0x2B or 0x2C or 0x3A or 0x3B or 0x3C.
  - The IPv4 length is valid if bytes 16-17 of the frame are <= 9000.
  - The IPv4 version is 4 and the IHL indicates no IPv4 options in the header if byte 14 is 0x45.

Note: A maximum IPv4 length of 9000 is selected since it is the standard JUMBO frame size for Maximum Transmission Unit (MTU). In most cases it will be closer to 1500.

## Tx_firewall: Do not copy disallowed frame (RC_INSPECTA_00-HLR-14)))
The TX firewall shall not copy any frame originating from an input port to its output port if it does not match a valid copy frame as defined in other HLRs.

## Tx_firewall: No output on empty input (RC_INSPECTA_00-HLR-16)))
The TX firewall shall not place any data in an output port when its corresponding input port does not have any data available.
