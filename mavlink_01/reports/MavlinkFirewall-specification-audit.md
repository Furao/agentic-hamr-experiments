# MavlinkFirewall GUMBO Specification Audit Report

**Component**: `MavlinkFirewall`  
**Model File**: `sysmlv2/open_platform/open_platform_Software.sysml`, lines 121–198  
**Date**: 2026-08-24
**Auditor**: HAMR GUMBO Contract Audit  
**Classification**: Security-Critical

## 1. Executive Summary

The MavlinkFirewall compute contract was checked against AP-1 through AP-9. It has
zero catalog findings. Each lane partitions present input into malformed, well-formed
blacklisted, or well-formed allowed cases and separately forbids fabricated output
when input is absent. Drop guarantees contain no permissive disjunct. Guarantee names
trace directly to HLR-19, HLR-21, or HLR-22.

The audit ran in specification-only mode because the new component has not yet been
generated. Demonstration tests are deferred to CompDev.3.

The CompDev loop-back strengthened the HLR-18 producer/consumer handshake: RxFirewall
now guarantees, and MavlinkFirewall assumes, a valid Ethernet/IPv4/UDP header whose
IPv4 and UDP declared lengths agree with the paired payload length. Consequently,
malformed headers are outside the accepted component boundary and reconstruction can
satisfy the HLR-22 IPv4/UDP output invariant. The revised model is type-clean.

## 2. Findings

No AP-1 through AP-9 finding was identified.

### Unscored reconstruction-predicate limitation

This is not scored because it is not an anti-pattern in the approved catalog.
`GumboLib::header_payload_pair_reconstructs_frame` is abstract. This mirrors the Rx
contract workaround after HAMR's array-index rewriter crashed on a concrete quantified
cross-array relation. The contract requires the predicate but its byte-copy semantics
must be concretized in generated Verus before implementation verification can provide
lossless-reconstruction assurance.

Required CompDev.3 follow-up:

1. Define the concrete Verus reconstruction relation over exactly 42 header bytes and
   `payload_length` MAVLink bytes.
2. Probe the regenerated GUMBOX postcondition with altered header, altered payload,
   wrong length, nonzero padding, and cross-lane examples.
3. Add direct framing tests for v1, unsigned v2, signed v2, unsupported incompatibility
   flags, truncation, and each HLR-19 command form.

## 3. Catalog Coverage Summary

| Anti-pattern | Result | Evidence |
|---|---|---|
| AP-1 Tautology | Clear | Every clause constrains output presence or reconstruction. |
| AP-2 Weak drop disjunct | Clear | HLR-19 and malformed HLR-22 cases require only `NoSend`. |
| AP-3 Missing no-input rule | Clear | HLR-21 forbids output on all four lanes. |
| AP-4 Unreferenced security field | Clear | Magic, declared length, incompatibility/signature framing, message ID, command bytes, and transport lengths participate in decisions. |
| AP-5 Incomplete partition | Clear | Malformed, well-formed blacklisted, and well-formed non-blacklisted cover every present input. |
| AP-6 Missing output invariant | Clear | HLR-22 integration guarantees require IPv4/UDP outputs. |
| AP-7 Overlap/contradiction | Clear | The three present-input classes are disjoint. |
| AP-8 Asymmetric handshake | Clear | Rx HLR-18 output guarantees exactly match MavlinkFirewall HLR-18 input assumptions. |
| AP-9 Variation | Not applicable | No freshness or randomness requirement exists. |

## 4. Demonstration Tests

Tests are deferred to `CompDev.3` after CodeGen creates the component crate. There are
no scored finding IDs awaiting demonstration; the unscored reconstruction and framing
cases above remain mandatory.

### CompDev follow-up resolution (2026-08-21)

The implementation reconstructs the fixed 42-byte header and 1558-byte payload into
the existing 1600-byte raw frame only when the generated framing/blacklist predicate
allows the pair. Its Verus boundary guarantees the concrete byte relation and valid
IPv4/UDP output. Direct GUMBOX probes reject altered header bytes, altered payload
bytes, inconsistent transport lengths, and cross-lane output. Manual and property
tests cover MAVLink v1, unsigned v2, signed v2, malformed magic/length/flags, command
truncation, all four HLR-19 command encodings, every lane, and exact reconstruction.
The generated GUMBOX file has 36/36 functions and 240/240 executable lines covered.

### CR-01 W4 offset-correction re-audit (2026-08-24)

The contract and its GUMBO library predicates were re-audited in full mode after the
developer corrected HLR-19. The v1 `COMMAND_INT`, v1 `COMMAND_LONG`, v2
`COMMAND_INT`, and v2 `COMMAND_LONG` predicates now inspect bytes 33–34, 34–35,
37–38, and 38–39 respectively, and `mavlink_command_field_present` requires the
corresponding minimum payload lengths 35, 36, 39, and 40 before those indices are
used. HAMR SysML type-checking reports `Well-formed!`.

AP-1 through AP-9 remain clear: the correction changes only the safe indexed command
predicate and does not weaken the existing complete/disjoint input partition,
fail-closed guarantees, no-input behavior, reconstruction constraint, or integration
handshake. There are zero new or open findings. W4 demonstration tests remain
mandatory for all four corrected offsets and all four superseded-offset near misses
after regeneration.

W4 CompDev supplied those demonstrations: direct GUMBOX postcondition tests reject
forwarding each corrected-offset blacklist message and accept exact reconstruction
for each superseded-offset near miss. The implementation tests repeat both behaviors
through every lane. All 12 tests pass; fresh isolated coverage records 36/36 GUMBOX
functions and 240/240 GUMBOX lines, plus 5/5 `initialize` and 24/24
`timeTriggered` lines.
