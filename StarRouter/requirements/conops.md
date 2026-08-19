---
title: "ConOps – StarRouter"
version: "0.1"
date: "2026-08-19"
authors: "StarRouter development team"
status: "Draft"
safety_integrity_level: "Not assigned"
security_classification: "Not assigned"
---

# ConOps – StarRouter

## 0. Developer Concept (Verbatim)

The developer directed the workflow to use `requirements/manual_reqs.csv` as input. Its contents at workflow launch were:

```csv
id;requirement
REQ-001;"The system shall have a single router"
REQ-002;"The system shall have 4 clients"
REQ-003;"Client_0 shall have the id 0"
REQ-004;"Client_1 shall have the id 1"
REQ-005;"Client_2 shall have the id 2"
REQ-006;"Client_3 shall have the id 3"
REQ-007;"Each client shall run every 2 seconds"
REQ-008;"On each compute dispatch, a client shall perform the following to send data: 1. generate a pseudo-random unsigned 8-bit integer, destination id `d` such that `0<=d<=8 || d==255`. 2. Generate a pseudo-random unsigned 64-bit integer value `v`. 3. Publish `d` and `v` to the star router."
REQ-009;"On each compute dispatch, if a client has received a value on its input the client shall log that value. If the client has not received data, it does nothing."
REQ-010;"The Router shall run once every second"
REQ-011;"On each compute dispatch, for each client input, if the input has data and the received destination id matches an existing client, the Router shall publish that input value to the output value corresponding to the destination client."
REQ-012;"On each compute dispatch, for each client input, if the input has data and the received destination id matches 255 (BROADCAST), the Router shall publish that input value to the output value for all clients."
REQ-013;"On each compute dispatch, for each client input, if the input has data and the received destination id does not match an existing client id and the received destination id is not 255 (BROADCAST), then the Router shall do nothing with the input value."
```

Audited elicitation responses, in order:

> 1. This is a routing test system

> 2. This is a system that will run on AARCH64 Qemu and be generated using HAMR, sel4, Rust, and microkit

> 3. closed except for client logs

> 6. yes

> 4. Silently drop

> no

## 1. Purpose and Scope

StarRouter is a closed routing test system used to exercise unicast, broadcast, and invalid-destination handling in a HAMR-generated component architecture.

**In scope**

- Four periodic clients and one periodic star router.
- Pseudo-random message generation by each client.
- Unicast routing to client IDs 0 through 3.
- Broadcast routing using destination ID 255.
- Intentional generation and silent dropping of invalid destination IDs 4 through 8.
- Client logging of received values.
- Deployment to AArch64 QEMU using HAMR, Rust, seL4, and Microkit.

**Out of scope**

- External network or device interfaces.
- Interactive human control.
- Persistent storage, retransmission, delivery acknowledgement, or recovery.
- Additional safety or security behavior beyond component isolation and specified dropping behavior.

## 2. System Overview

Each of four clients periodically creates a message containing an unsigned 8-bit destination ID and unsigned 64-bit value. The router examines messages received from client inputs and forwards valid unicast messages to the selected client, forwards broadcasts to all clients, and silently drops invalid or undeliverable messages. Clients log received values.

**Primary objectives**

- Demonstrate correct routing for client IDs 0 through 3.
- Demonstrate broadcast routing for destination ID 255.
- Demonstrate silent rejection of intentionally invalid destination IDs 4 through 8.
- Execute as a HAMR-generated Rust/seL4/Microkit system on AArch64 QEMU.

**Stakeholders**

- StarRouter developers and testers.

## 3. Operational Environment

StarRouter executes on an AArch64 QEMU target. HAMR generates the Rust implementation and seL4 Microkit deployment artifacts. The modeled system is closed: clients and the router communicate only through modeled ports, and client logs are its only externally observable output.

No environmental, regulatory, safety-integrity, or security-classification constraints have been assigned.

## 4. User and Stakeholder Characteristics

There is no operational human-in-the-loop. Developers and testers observe client logs to assess routing behavior and generated-system execution.

## 5. Operational Concepts and Scenarios

### Normal Mode

**OPS-001: Generate and route a unicast message**

1. A client dispatches every two seconds and generates a destination ID and value.
2. The client publishes the message to the router.
3. The router dispatches every second and inspects available client inputs.
4. When the destination is 0 through 3, the router publishes the value toward the corresponding client.
5. The destination client logs the received value on its next dispatch.

**OPS-002: Generate and route a broadcast message**

1. A client generates destination ID 255 and a value.
2. The router publishes the value toward all four clients.
3. Each receiving client logs the value.

**OPS-003: Exercise invalid-destination handling**

1. A client intentionally generates a destination ID from 4 through 8.
2. The router recognizes that the destination does not identify a client and is not 255.
3. The router silently drops the message and emits no corresponding output.

### Degraded Mode

Messages affected by client failure, router failure, missed dispatch, or inability to deliver are silently dropped. The system performs no acknowledgement, retry, recovery, or compensating output.

## 6. System Functions

| ID | Function | Description | Criticality |
|---|---|---|---|
| FUNC-1 | Generate message | Produce a destination ID and unsigned 64-bit value at each client dispatch | Low |
| FUNC-2 | Route unicast | Forward a valid unicast value to its addressed client | Low |
| FUNC-3 | Route broadcast | Forward a broadcast value to all clients | Low |
| FUNC-4 | Reject invalid destination | Emit no output for destinations 4 through 8 | Low |
| FUNC-5 | Log received value | Record a value received by a client | Low |

## 7. Safety and Security Operational Concepts

No additional safety or security properties were requested. HAMR/seL4 component isolation is part of the selected deployment approach. Invalid and undeliverable messages are silently dropped.

## 8. Impacts and Transition

This is a new routing test system. Development proceeds from requirements through SysMLv2 modeling, HAMR generation, component implementation, verification, and execution on AArch64 QEMU.

## 9. Assumptions, Constraints, and Open Issues

**Constraints**

1. Exactly one router and four clients are modeled.
2. Client IDs are exactly 0, 1, 2, and 3.
3. Clients dispatch every two seconds; the router dispatches every second.
4. Destination IDs use an unsigned 8-bit representation and values use unsigned 64-bit representation.
5. The target stack is AArch64 QEMU, HAMR, Rust, seL4, and Microkit.
6. Each event data port queue has capacity 1 and silently drops a new arrival when full.
7. When multiple messages compete for one destination in a Router dispatch, the message from the highest-numbered source client wins.

**Open issues**

None currently identified.

## 10. Traceability

The original `REQ-001` through `REQ-013` statements are preserved in Section 0 and refined in `requirements/requirements.md` without changing their IDs.

## Appendix A: Domain Model

| ID | Type | Name | Definition | Key properties | Relationships |
|---|---|---|---|---|---|
| DM-001 | Entity | Client | Periodic message producer and consumer | IDs 0–3; 2 s period | sends to Router; receives from Router |
| DM-002 | Entity | Router | Central periodic routing component | one instance; 1 s period | receives from and sends to all Clients |
| DM-003 | Entity | Message | Routed test datum | destination: U8; value: U64 | generated by Client; routed by Router |
| DM-004 | Condition | ValidUnicast | Destination identifies an existing client | destination 0–3 | causes unicast routing |
| DM-005 | Condition | Broadcast | Destination selects every client | destination 255 | causes broadcast routing |
| DM-006 | Condition | InvalidDestination | Destination identifies no client and is not broadcast | intentionally 4–8 | causes silent drop |
| DM-007 | Action | LogValue | Client records a received value | externally observable | consumes a routed value |

```mermaid
graph LR
  C0[Client 0] --> R[Star Router]
  C1[Client 1] --> R
  C2[Client 2] --> R
  C3[Client 3] --> R
  R --> C0
  R --> C1
  R --> C2
  R --> C3
```
