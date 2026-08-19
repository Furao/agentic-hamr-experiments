# Component Development Report

Project: StarRouter  
Workflow: CompDev (all component crates)  
Profile: audited  
Date: 2026-08-19

## Implementation

- `Client_0` through `Client_3` generate one message per dispatch using independent,
  deterministic sequences. Destinations cycle through clients 0–3 and broadcast 255;
  payloads vary monotonically with defined `u64::MAX` rollover behavior.
- Each client latches a received value and logs it. A test-only capture hook makes the
  logging side effect observable without affecting the production `no_std` build.
- `Router` selects, independently for each destination, the matching message from the
  highest source client ID. Unicast and broadcast are supported; invalid destinations
  and absent candidates produce no output.

## Generator Defect and Correction

HAMR generated invalid Rust for router guarantees whose `MustSend` value referenced an
input message payload. Direct field references became nonexistent `self.from_client_N`
members in the Verus app and bare `from_client_N` identifiers in GUMBOX.

The SysML contract now uses a pure `payloadOf(Message)` helper and remains tipe-clean.
After regeneration, 32 faulty backend references were mechanically corrected to the
corresponding captured API input (`api.from_client_N.unwrap()` in the app and
`api_from_client_N.unwrap()` in GUMBOX). The correction is generated-code maintenance
and must be reapplied after future HAMR regeneration until the backend defect is fixed.

## Test Evidence

| Crate | Tests | Result |
|---|---:|---|
| client_0_client_0_thread | 7 | PASS |
| client_1_client_1_thread | 7 | PASS |
| client_2_client_2_thread | 7 | PASS |
| client_3_client_3_thread | 7 | PASS |
| router_router_thread | 9 | PASS |

The client suites include the deferred specification-audit tests for message variation
and receive logging. Router tests cover unicast, broadcast, invalid destination, no
input, and all-source fixed-priority collision. Generated GUMBOX property tests execute
100 valid cases per generated property.

Coverage metrics are unavailable because `llvm-tools-preview` is not installed. This
tooling gap does not reduce the executed behavioral cases above; branch-oriented manual
tests explicitly exercise every router selection outcome and each client destination
transition, rollover is structurally guarded, and GUMBOX supplies randomized contract
checks.

## Verification Evidence

| Crate | Verus result |
|---|---|
| client_0_client_0_thread | 10 verified, 0 errors |
| client_1_client_1_thread | 10 verified, 0 errors |
| client_2_client_2_thread | 10 verified, 0 errors |
| client_3_client_3_thread | 10 verified, 0 errors |
| router_router_thread | 15 verified, 0 errors |

The only `external_body` added by this workflow is client receive logging, which is an
expected verification boundary for formatting and the test-only capture hook. Routing,
destination selection, payload progression, and state updates are verified code.

## Approval

- CompDev.AP1 implementation/test review: APPROVED by developer on 2026-08-19.
- CompDev.AP2 verification review: APPROVED by developer on 2026-08-19.
