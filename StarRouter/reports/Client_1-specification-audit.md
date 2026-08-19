# Client_1 GUMBO Specification Audit Report

**Component**: `Client_1` (inherits `Client_Thread`)
**Model File**: `sysmlv2/StarRouter/StarRouter_Software.sysml`, contract lines 6–54; specialization line 60
**Date**: 2026-08-19
**Auditor**: HAMR GUMBO Contract Audit
**Classification**: Non-Critical Test Component
**Mode**: Specification-only (generated crate not yet available)

## 1. Executive Summary

The inherited client contract requires one message per dispatch, restricts destinations to 0–8 or 255, and models receive-side consumption with a `last_received` latch. It completely distinguishes receive-event and no-receive-event cases.

One Low finding applies: the single-dispatch range/set contract cannot prove the requirement's pseudo-random variation. This is the cataloged AP-9 limitation and is resolved by a mandatory downstream variation-test obligation at `CompDev.3`, not by exposing PRNG mechanism as GUMBO state.

The logging side effect is not expressible in GUMBO. The selected latch design follows `hamr-sysml-patterns.md §7`; `CompDev.3` must additionally test a logging capture hook. This is a structural test obligation, not a scored anti-pattern finding.

## 2. Findings

### F1: Pseudo-random variation is not machine-checked by the range/set contract

**Severity**: Low
**Location**: `sysmlv2/StarRouter/StarRouter_Software.sysml`, lines 27–47
**Anti-pattern**: AP-9 — Range Contract Without Variation Guarantee
**Status**: Resolved by required deferred test at `CompDev.3`

**Current specification**:

```gumbo
def validDestination(d: Base_Types::Unsigned_8): Base_Types::Boolean :=
    (d <= 8 [u8]) or (d == 255 [u8]);

guarantee CLIENT_REQ_002_Send_One_Message:
    MustSend(tx);

guarantee CLIENT_REQ_002_Destination_Set:
    validDestination(tx.destination);
```

**Problem**: A constant message satisfies the single-dispatch contract even though REQ-008 says destination and payload are pseudo-random. Promoting PRNG seed state into GUMBO would expose an implementation mechanism contrary to `hamr-sysml-patterns.md §§4–5`.

**Concrete example**: On every dispatch, emit `Message { destination = 0, payload = 0 }`. Every dispatch satisfies the contract, but the observed sequence does not vary.

**Impact**: A degenerate generator can pass contract verification while failing the routing-test intent.

**Recommendation**: At `CompDev.3`, add a variation test that invokes at least 10 dispatches and asserts that more than one distinct generated message is observed. Keep PRNG state implementation-local. Also add the §7 capture-hook test proving that a received value is actually logged.

## 3. Summary Table

| ID | Finding | Severity | Anti-pattern | Category | Resolution |
|---|---|---|---|---|---|
| F1 | Pseudo-random variation not machine-checked | Low | AP-9 | Completeness | Deferred mandatory variation test at CompDev.3 |

## 4. Demonstration Tests

Generated code does not yet exist, so tests are deferred to `CompDev.3`.

| Deferred test | Finding or obligation |
|---|---|
| `client_1_generated_messages_vary` | F1 / AP-9 |
| `client_1_logs_received_value` | Logging side-effect obligation from hamr-sysml-patterns.md §7 |

