# StarRouter System Requirements

## 1. Purpose and System Boundary

StarRouter is a closed routing test system deployed on AArch64 QEMU using HAMR-generated Rust components, seL4, and Microkit. It contains one router and four clients. Client logs are the only externally observable application output.

The requirements below retain the IDs from `manual_reqs.csv`; derived requirements continue the sequence. “Shall” statements are normative.

## 2. Architecture and Identity

### REQ-001 — Single router

The system shall contain exactly one Router component.

### REQ-002 — Four clients

The system shall contain exactly four Client components named `Client_0`, `Client_1`, `Client_2`, and `Client_3`.

### REQ-003 — Client 0 identity

`Client_0` shall have client ID 0.

### REQ-004 — Client 1 identity

`Client_1` shall have client ID 1.

### REQ-005 — Client 2 identity

`Client_2` shall have client ID 2.

### REQ-006 — Client 3 identity

`Client_3` shall have client ID 3.

## 3. Client Behavior

### REQ-007 — Client period

Each client shall be periodic with a period of 2 seconds.

### REQ-008 — Message generation

On each compute dispatch, each client shall:

1. Generate a pseudo-random unsigned 8-bit destination `d` in `{0,1,2,3,4,5,6,7,8,255}`.
2. Generate a pseudo-random unsigned 64-bit value `v`.
3. Publish one message `(destination=d, value=v)` to its Router-bound output.

Destination IDs 4 through 8 are intentionally generated invalid destinations used to test rejection behavior. Destination ID 255 denotes broadcast.

### REQ-009 — Client receive behavior

On each compute dispatch, if a client input contains a value, the client shall log that value. If no value is present, the client shall perform no receive-side action and emit no receive-side output.

## 4. Router Behavior

### REQ-010 — Router period

The Router shall be periodic with a period of 1 second.

### REQ-011 — Unicast routing

On each Router compute dispatch, a received message whose destination equals an existing client ID 0 through 3 shall be a candidate for publication of its value to that destination client's output.

### REQ-012 — Broadcast routing

On each Router compute dispatch, a received message whose destination equals 255 shall be a candidate for publication of its value to each of the four client outputs, including the source client.

### REQ-013 — Invalid-destination rejection

On each Router compute dispatch, a received message whose destination is not an existing client ID and is not 255 shall be silently dropped and shall produce no client output.

### REQ-014 — Deterministic contention priority

For each destination client output during a Router compute dispatch, if two or more received messages are candidates for that output, the Router shall publish only the candidate originating from the highest-numbered source client ID. Thus source priority is `Client_3` > `Client_2` > `Client_1` > `Client_0`.

This rule applies uniformly when the competing candidates arise from unicast messages, broadcast messages, or both.

## 5. Communication and Failure Behavior

### REQ-015 — Queue capacity and overflow

Every event data port queue shall have capacity 1. When a new arrival encounters a full queue, the new arrival shall be silently dropped and the already queued item shall remain unchanged.

### REQ-016 — Undeliverable data

Data affected by client failure, Router failure, a missed dispatch, or inability to deliver shall be silently dropped. The system shall not acknowledge, retry, persist, or recover such data.

## 6. Deployment Constraints

### REQ-017 — Target platform

The system shall be generated with HAMR as Rust components for seL4 Microkit and shall execute on an AArch64 QEMU target.

## 7. Requirement Traceability

| Requirement | Source |
|---|---|
| REQ-001–REQ-013 | `requirements/manual_reqs.csv`, refined for testability without changing intent |
| REQ-014 | Audited RequirementsGaps answer: fixed priority; higher source client ID wins |
| REQ-015 | Audited RequirementsGaps answer: capacity 1; drop new arrival when full |
| REQ-016 | Audited SystemConcept answer: silently drop |
| REQ-017 | Audited SystemConcept deployment answer |

## 8. Verification Summary

REQ-001 through REQ-007, REQ-010, REQ-015, and REQ-017 are checked against the SysML/HAMR configuration. REQ-008, REQ-009, and REQ-011 through REQ-014 are checked with component contracts and tests. REQ-016 is checked where failure and overflow states are represented by the platform and test harness.
