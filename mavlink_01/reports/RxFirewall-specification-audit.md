# RxFirewall GUMBO Specification Audit Report

**Component**: `RxFirewall`  
**Model File**: `sysmlv2/open_platform/open_platform_Software.sysml`, lines 22–107  
**Date**: 2026-08-21  
**Auditor**: HAMR GUMBO Contract Audit  
**Classification**: Security-Critical

## 1. Executive Summary

The revised RxFirewall contract was checked against AP-1 through AP-9 in the contract
audit catalog. It has zero catalog findings. Each lane has a complete and disjoint
direct/MAVLink/drop partition, explicit no-input/no-output behavior on both outputs,
exclusive routing, unchanged direct-frame equality, a header/payload relation for the
MAVLink route, and component-owned integration guarantees.

Following developer review, `valid_ipv4_udp` was revised to compose the named
`udp_length`, `udp_length_has_header`, `udp_length_matches_ipv4`, and
`wellformed_udp_segment` functions. The refactor preserves the predicate semantics,
makes the UDP well-formedness purpose explicit, and type-checks cleanly.

Guarantee identifiers were also aligned to the supplied component requirement IDs:
HLR-5 for ARP pass-through, HLR-13 for permitted UDP, HLR-18 for MAVLink routing,
HLR-15 for disallowed-frame drop, and HLR-17 for no-input behavior. The former
combined direct-route clause was split so each behavioral guarantee has an unambiguous
requirement trace.

The audit ran in specification-only mode even though a baseline Rx crate exists,
because its generated GUMBOX functions predate the CR-01 model contracts. Direct
demonstration tests against those stale functions would not audit this specification.

## 2. Findings

No AP-1 through AP-9 finding was identified.

### Unscored toolchain limitation for discussion

This is not scored because it is not an anti-pattern in the approved catalog.
`GumboLib::frame_matches_header_payload_pair` is an abstract specification predicate
(`GumboLib.sysml`, lines 185–187). A concrete quantified relation over the input frame,
42-byte header, and 1558-byte payload caused the HAMR type checker to terminate with
`java.lang.Error: Infeasible: i,i` in `ArrayIndexRewriter`. The abstract predicate
keeps the intended relation named in every MAVLink-route guarantee but does not give
the generated verifier a concrete byte-copy definition by itself.

Required follow-up in `CompDev.3`:

1. Give the generated Verus specification a concrete, safe byte-copy relation using
   implementation-level sequence/array reasoning that the GUMBO rewriter accepts.
2. Add GUMBOX/specification tests for incorrect header bytes, incorrect payload bytes,
   incorrect payload length, cross-lane pairing, and truncation.
3. Re-run this audit against regenerated GUMBOX functions and do not waive any
   admitted mismatch between input bytes and the emitted pair.

### CompDev follow-up resolution (2026-08-21)

The generated Verus and executable predicates now define the split relation
concretely: bytes 0–41 equal the header array, bytes 42–1599 equal the payload
array, `header_length == 42`, and `payload_length <= 1558`. `firewall_core` now
defines `valid_udp_frame` through named predicates for IPv4/UDP framing, the
minimum UDP-header length, and UDP/IPv4 declared-length consistency, and
verifiably parses the bounded IPv4 and exact UDP lengths plus both UDP ports;
RxFirewall proves its direct/MAVLink/drop classification from those parsed facts.
Only the mechanical fixed-array copy is an `external_body`, with the concrete
byte relation as its postcondition. The required incorrect-header,
incorrect-payload, invalid-length, cross-lane, and truncation demonstrations all
pass. The regenerated Rx GUMBOX file has 39/39 functions and 321/321 executable
lines covered.

## 3. Catalog Coverage Summary

| Anti-pattern | Result | Evidence |
|---|---|---|
| AP-1 Tautology | Clear | Every clause constrains routing, output presence, or output content. |
| AP-2 Weak drop disjunct | Clear | Drop consequents require `NoSend` on both outputs. |
| AP-3 Missing no-input rule | Clear | `rxN_no_input` covers both outputs on all four lanes. |
| AP-4 Unreferenced security field | Clear | Raw byte arrays have no latent security flag; all routing-relevant header fields are consumed by library predicates. |
| AP-5 Incomplete partition | Clear | `rx_direct_allowed`, `rx_route_to_mavlink`, and their complement cover every present input. |
| AP-6 Missing output invariant | Clear | Direct outputs guarantee allowed policy; MAVLink outputs guarantee structural bounds. |
| AP-7 Overlap/contradiction | Clear | Direct destination 68 and MAVLink destination 14562 make pass partitions disjoint; drop is their complement. |
| AP-8 Asymmetric handshake | Clear | No receiver-context assumptions are embedded in the reusable compute contract. |
| AP-9 Variation | Not applicable | No freshness or randomness requirement exists. |

## 4. Demonstration Tests

Demonstration tests are deferred to `CompDev.3` after CodeGen refreshes the Rx crate.
There are no catalog finding IDs awaiting demonstration. The unscored abstract-copy
predicate follow-up cases listed above are mandatory validation tests.
