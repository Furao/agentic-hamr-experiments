# From Sketch to Assured System Change

## What the MAVLink firewall experiment says about agentic development for DoD systems

This report tells the story of one developer using the HAMR-agent-context workflow
framework to make a security-relevant architectural change to an unmanned-aircraft
platform. It is written for program managers, technology evaluators, and HAMR team
members who may not know this example or the workflow framework.

The primary evidence is the [recorded development session](session-transcript.md), which
ran for 3 hours 52 minutes wall-clock and 2 hours 6 minutes of measured active time. In
that session, one Codex agent handled 45 user turns and 309 tool calls while moving from
an informal requirements sketch through requirements, SysMLv2 architecture, GUMBO
contracts, HAMR code generation, Rust implementation, testing, Verus verification, and
a ZCU102 Microkit image build. Those figures demonstrate activity and breadth, not a
calibrated labor-savings claim. The separate [effort report](EFFORT-mavlink_01-2026-08-21.md)
estimates the replacement value of generated artifacts, but labels its productivity
model as uncalibrated; this report therefore uses it only as supporting context.

The session is interesting not because an agent wrote code quickly, but because the
agent was not permitted to treat code as the authoritative description of the change.
The workflow repeatedly drove the work back to requirements, models, contracts, and
proof obligations. It stopped at explicit audit points where the developer saw what
changed, could inspect the actual artifacts, and had to approve continuation. Several
iterations were caused by agents or formal tools finding specification gaps rather than
ordinary coding mistakes. Several others came from the developer improving clarity and
traceability after reviewing apparently successful agent work.

That is the core result of the experiment: automation increased the amount of work that
could be carried out autonomously, while model-based governance kept the autonomous
work subordinate to an engineering argument that a human could review.

## 1. The system and the requested security change

The Open Platform is a virtualized UAS system on a Xilinx ZCU102. seL4 Microkit provides
the component isolation and static deployment substrate. Security-sensitive components
are written in Rust; the VMM that hosts Linux and ArduPilot is written in C. HAMR uses
the SysMLv2 system model to generate component infrastructure, communication artifacts,
Microkit configuration, executable GUMBO contract oracles, and Verus proof artifacts.

Before the change, inbound Ethernet traffic flowed from the driver through one network
firewall to the VMM. The change inserted a protocol-specific firewall on the path used
by ground-control-station MAVLink traffic:

```text
Inbound Ethernet
      |
      v
LowLevelEthernetDriver
      |
      v
RxFirewall -------- allowed non-MAVLink traffic --------> VMM/ArduPilot
      |
      | MAVLink-bound UDP, split atomically into header + payload
      v
MavlinkFirewall ---- allowed and reconstructed frame ----> VMM/ArduPilot

VMM/ArduPilot ------ outbound traffic ------> TxFirewall ------> Driver
```

Each logical connection has four separate event-data lanes. This is a project workaround
for queue capacity one, so the model, contracts, tests, schedule, and proof all had to
account for four corresponding paths. The new firewall was to reject MAVLink v1 and v2
`COMMAND_INT` and `COMMAND_LONG` messages containing
`MAV_CMD_FLASH_BOOTLOADER` (42650), reject malformed traffic, and reconstruct allowed
traffic without changing any byte.

### The developer's starting point

The developer supplied [`updated_reqs.md`](../action-requests/CR-01-add-mavlink-firewall/updated_reqs.md)
as the input “sketch” to ChangePlan. It contained useful but informal material:

- a five-component architectural narrative;
- the new RxFirewall routing responsibility;
- the proposed MavlinkFirewall policy for two message IDs and two protocol versions;
- the four-lane constraint;
- the expectation that Rust, verification, and manual hardware testing would be used;
- an instruction to prefix Make invocations with `SYSTEM_MAKEFILE=custom.mk`;
- a warning that the VMM was handwritten outside normal HAMR regeneration; and
- a request that the LowLevelEthernetDriver and TxFirewall not require behavioral
  changes.

The canonical sketch was corrected after the recorded session, on August 24, to repair
the four HLR-19 command-field offsets. The linked file now contains those corrected
offsets. The transcript and the epilogue in Section 10 preserve the distinction between
the original session and that later correction.

This was a realistic change input: detailed enough to communicate intent, but not
complete enough to implement safely without interpretation. ChangePlan's first job was
therefore not coding. It was controlled elicitation.

## 2. Planning was an engineering activity, not prompt polishing

### Establishing the change boundary

At the [first ChangePlan audit interaction](session-transcript.md#assistant-final_answer-2),
the agent asked the developer to pin the baseline, choose wave granularity, name the
approver, define test and verification scope, decide which planning artifacts were to
change, identify frozen components, and request any special report content. It also
called out uncommitted files and asked whether they belonged to the baseline. The
developer answered that:

- commit `12d8c412...` was the intended baseline;
- the work should be divided into separate increments;
- the developer would approve the plan;
- manual hardware testing was required;
- verification should cover the whole system;
- ConOps, system requirements, component requirements, and the data dictionary should
  all be updated;
- LowLevelEthernetDriver and TxFirewall should remain unchanged; and
- the final report should include per-commit detail.

These questions turned a broad desire—“add a protocol-specific firewall”—into a change
control envelope. They also supplied negative requirements. Preserving the outbound
path and two existing components was something the agent later had to demonstrate, not
merely assume.

### The consistency gate found blocking ambiguities

The baseline comparison then found three ambiguities that would materially change the
implementation. The agent stopped at the [ChangePlan consistency review](session-transcript.md#assistant-final_answer-4)
instead of selecting answers on the developer's behalf:

1. Did MavlinkFirewall receive a raw Ethernet frame, or a separately represented header
   and MAVLink message?
2. What did “well-formed MAVLink” require—only framing and declared length, or CRC and
   MAVLink 2 signature validation as well? What happened to malformed input?
3. The new sketch omitted the existing inbound TCP whitelist. Was that intentional?

The dialogue refined the first answer further. “Ethernet payload” was itself ambiguous,
because it commonly includes IPv4 and UDP headers. The developer ultimately specified
an atomic pair consisting of a 42-byte Ethernet + IPv4-without-options + UDP header and
a payload beginning at the MAVLink magic byte. The firewall would validate framing and
declared lengths, but not CRCs or MAVLink 2 signatures. Every malformed message would
be dropped, and all inbound TCP would now be blocked. The agent recorded this at the
[resolved consistency gate](session-transcript.md#tool-call--shell-call_cbvn5eeiq3nnpz2nzm3ifxxs)
before continuing its impact analysis.

The importance of this exchange is easy to understate. Each answer changes the security
boundary. Header placement changes every byte offset. CRC/signature validation changes
the parser and acceptance policy. Removing HLR-6 changes deployed network behavior.
Had an agent silently guessed, it could have produced internally consistent code and
proofs for the wrong system.

### Turning one change into three reviewable waves

The [draft ChangePlan review](session-transcript.md#assistant-final_answer-9) proposed
three waves, which the developer approved:

| Wave | Plain-language purpose | Why it ended in an audit point |
|---|---|---|
| W1 | Establish the new requirements, architecture, types, component contracts, generated scaffold, schedule, and system property. | A developer could approve the meaning and shape of the system before application behavior was implemented. |
| W2 | Change RxFirewall to distinguish direct traffic, MAVLink traffic, and rejected traffic; split MAVLink-bound frames into the atomic pair. | Routing is a security boundary of its own and could be tested and proved independently. |
| W3 | Implement MavlinkFirewall, restore allowed frames, verify the composed security property, integrate the VMM, build the target image, and perform hardware acceptance. | Protocol filtering and whole-system integration received a separate evidence package. |

The agent also found that the named baseline did not initially pin all surveyed project
files. It required those artifacts to be captured immutably before execution. Planning
ended with an approved, versioned [change plan](../action-requests/CR-01-add-mavlink-firewall/change-plan.md);
it did not automatically authorize implementation.

The developer separately launched execution with
[`$changeexec CR`](session-transcript.md#user-14). ChangeExec warned that it was a draft
workflow, resolved the shorthand to CR-01, verified plan approval, and performed a drift
check. The only drift was the approved plan, archived sketch, and status record, so the
agent could show that the implementation impact analysis was still valid.

## 3. W1: make the change explicit before implementing it

W1 illustrates the strongest difference between this experiment and an unconstrained
coding-agent session. A large amount of agent work occurred, but its product was first
an approved formalized description of the change.

### Requirements elicitation and approval

SysPlanAndReq asked questions not settled by the sketch. In the dialogue beginning at
the [SysPlanAndReq elicitation](session-transcript.md#assistant-final_answer-11), the
developer decided that MavlinkFirewall would match RxFirewall's 1000 ms period, 300 ms
compute time, and 1 MiB stack; retain the 1600-byte frame bound rather than expanding
to the 9000-byte maximum mentioned in prose; use the fixed 42/1558 split; and require
only the schedule ordering needed to execute RxFirewall before MavlinkFirewall. When
the developer asked what “fail closed” meant, the agent made the consequence concrete:
no output for a missing half of the pair, out-of-range or inconsistent lengths,
malformed or truncated MAVLink, or an internal validation failure. The developer
approved that behavior.

The resulting [`ConOps`](../requirements/conops.md),
[`system requirements`](../requirements/requirements.md),
[`component requirements`](../requirements/component-requirements.md), and
[`data dictionary`](../requirements/data-dictionary.md) were not silently carried into
the next phase. At [SysPlanAndReq.AP1](session-transcript.md#assistant-final_answer-12),
the agent summarized the 1600/42/1558 bounds, atomic four-lane pairing, fail-closed
conditions, validation boundary, TCP retirement, stable IDs, and hardware acceptance
cases, linked the actual documents, and asked for approval.

This is a critical audit point. Natural-language requirements remain where operational
intent, assumptions, and verification methods can be reviewed without reading Rust or
SMT obligations. Approving them creates the baseline against which later models and
implementations are judged.

### Architecture as a formal system abstraction

The agent next edited the SysMLv2 model rather than directly constructing Microkit and
Rust plumbing. It added `EthernetUdpHeader`, `MavlinkPayload`, and the atomic
`HeaderPayloadPair`; modeled the periodic Rust firewall in domain 6; added four
Rx-to-MAVLink connections and four filtered connections to the VMM; and retained the
four direct lanes. HAMR's model type checker reported `Well-formed!`.

At the [SysModeling approval point](session-transcript.md#assistant-final_answer-15),
the developer was shown this bounded summary, direct links to the changed model files,
the unchanged interfaces, and the type-check result. Approval was requested before
GUMBO contracts were added. This made the architecture a reviewable system abstraction
rather than documentation generated after code happened to work.

The reviewed sources are the
[`data model`](../sysmlv2/open_platform/open_platform_Data_Model.sysml),
[`software model`](../sysmlv2/open_platform/open_platform_Software.sysml),
[`system connections`](../sysmlv2/open_platform/open_platform.sysml), and
[`deployment properties`](../sysmlv2/open_platform/open_platform_Properties.sysml).

### Contract construction exposed a HAMR tool failure

The first RxFirewall contract attempted to state the natural concrete relation: for
each byte position, the header and payload arrays correspond to the appropriate parts
of the original frame. HAMR's GUMBO array-index rewriter crashed with
`java.lang.Error: Infeasible: i,i`. The agent identified the failure at the
[Rx contract gate](session-transcript.md#assistant-final_answer-16) as a tool limitation
on quantified cross-array copying, not a syntax mistake or a reason to omit the
security condition.

The workaround was disciplined. The model used an explicit abstract predicate to name
the split/reconstruction relation, the limitation was written into the
[`RxFirewall specification audit`](../reports/RxFirewall-specification-audit.md), and
the workflow made a concrete Verus relation plus mismatch tests mandatory during
CompDev. The abstraction allowed model-level reasoning to proceed, but the obligation
could not be silently waived.

Developer review then improved the specification twice. At the
[first requested revision](session-transcript.md#user-21), the developer asked that
`valid_ipv4_udp` be decomposed into named abstract functions. The agent introduced
helpers for UDP length, minimum header size, IPv4/UDP length agreement, and UDP
well-formedness, then reran the full model type check. The intuition was readability
with proof value: a reviewer can see which protocol facts are being asserted, and a
failed proof can identify the missing fact rather than point to one opaque expression.

The developer next requested that supplied requirement IDs appear in guarantee names.
The agent split a combined direct-route clause into HLR-5 ARP and HLR-13 UDP guarantees
and aligned HLR-18 routing, HLR-15 drop, and HLR-17 no-input guarantees. The interaction
closed with the developer's [approval](session-transcript.md#user-23). This sequence is
a useful microcosm of agentic assurance:

```text
agent audit -> developer audit -> developer improvement request
            -> agent revision -> tool recheck -> developer approval
```

The subsequent [MavlinkFirewall specification audit](../reports/MavlinkFirewall-specification-audit.md)
found no AP-1 through AP-9 anti-patterns. At the
[MAVLink contract audit gate](session-transcript.md#assistant-final_answer-19), the
agent showed that the contract distinguished v1, unsigned v2, and signed v2 lengths;
dropped unsupported, inconsistent, truncated, blacklisted, or absent input; passed
only well-formed, non-blacklisted messages; used HLR-19/21/22 identifiers; and retained
the concrete reconstruction follow-up. The developer approved it.

### Integration checking found proof information that syntax checking did not

The integration workflow initially found that reusable contracts would produce no
receiver-side handshakes. A tool could have reported success vacuously because there
was nothing to prove. The agent instead added explicit HLR-traced assumptions on the
four Rx-to-MAVLink and four MAVLink-to-VMM connections, producing eight architectural
obligations instantiated 32 times across system variants.

Logika then reported that it could not prove indexing bytes 38–39 was in bounds. As
described in the [agent's diagnosis](session-transcript.md#assistant-commentary-23),
callers established the 1600-byte frame size, but the helper `udp_length` lacked its
own local guard and Logika did not propagate that fact through the function boundary.
Moving the size guard into each named predicate preserved the design and made the
proof modular. The second pass completed with `Integration constraints verified!`.

The practical lesson is that readable abstraction and provability have to be engineered
together. A helper's mathematical meaning was sound under its caller's assumptions,
but its contract did not carry enough local evidence for the automated prover. The
repair strengthened the specification interface, not the runtime algorithm.

This stage also exposed documentation friction: the workflow expected an
`integration_constraints/` evidence directory that the installed tool did not emit.
The agent searched for it, retained console evidence, and recorded the discrepancy
rather than inventing an artifact. The [integration gate](session-transcript.md#assistant-final_answer-20)
therefore established that the requirements-derived models and component contracts
were syntactically well formed, audited, non-vacuously connected, and had completed
their first behavioral consistency check before code generation.

### Code generation was supervised, not treated as a magic step

HAMR code generation required several iterations. The first invocation did not specify
which of two modeled systems to instantiate. The agent inspected the existing
deployment and selected `Platform::ZCU102_Impl`. The next invocation generated a
`microkit.system_fixme` because the existing editable system description lacked content
markers for the new MavlinkFirewall monitor and component. At the
[Microkit reconciliation](session-transcript.md#assistant-commentary-29), the agent
copied the required marker regions, reran generation, inspected its report and
attestation, confirmed output stayed under `hamr/microkit`, and removed the resolved
fixup file.

The durable generated evidence includes the
[`code-generation report`](../hamr/microkit/reporting/codegen_report_sysml.json) and
[`SysML attestation`](../hamr/microkit/attestation/sysml_attestation_report.json).

This is important supervision. Generated artifacts were not accepted simply because a
command ran. The selected system, output boundary, editable-region preservation,
warnings, errors, new artifacts, and stale intermediates were all checked.

The static schedule then had to reflect the new execution dependency. The
[schedule update](session-transcript.md#assistant-commentary-30) inserted the standard
30 ms pacer and a 300 ms domain-6 MavlinkFirewall monitor slot after RxFirewall. The
previous slots totaled 1620 ms; the revised sequence totaled the configured 1950 ms
major frame. The placement means a message classified by RxFirewall can be processed
by MavlinkFirewall before downstream consumption in the intended cycle.

### The system proof made composition an explicit assurance claim

At the [GUMBO system-verification step](session-transcript.md#assistant-commentary-32),
the agent added a top-level composition schema matching the deployed order and a
four-lane system property: if a prohibited MAVLink command is present at the firewall
input, the corresponding MavlinkFirewall output event is absent. This was deliberately
narrow. It claimed the new security property without making unjustified assertions
about unrelated existing components.

Several tooling/documentation issues surfaced:

- At the [`NoSend` interaction](session-transcript.md#assistant-commentary-33), HAMR
  rejected `NoSend` on a system-level alias because the construct is legal only for an
  outgoing event port inside a component contract. The equivalent system-state form
  was `not HasEvent(...)`. The diagnostic was printed even though the command returned
  exit code zero, illustrating why an agent must inspect output rather than rely only
  on process status.
- Attaching the composition to the nested `seL4` system produced no proof crate for the
  selected top-level ZCU102 generation root. The agent moved the same property to that
  root. It then looked for the documented `sys_proof_<name>` path, while HAMR actually
  emitted [`sys_mavlink_firewall_proof`](../hamr/microkit/crates/sys_mavlink_firewall_proof/).
  The [placement/naming investigation](session-transcript.md#assistant-commentary-34)
  exposed a documentation gap, not a missing proof.

The most interesting dependency came next. The system crate could not compile because
the two abstract split/reconstruction predicates had no generated developer
implementations. Those concrete semantics had been assigned to later component
development, but the W1 system proof already depended on them. The agent correctly
called this out as a [workflow dependency](session-transcript.md#assistant-commentary-37):
system verification needed the meaning of the predicates before the component workflows
that would normally implement them.

The [resolution](session-transcript.md#assistant-commentary-38) was not a placeholder.
The agent implemented the exact shared relation already mandated by the approved
contracts: header length 42, payload length at most 1558, original bytes 0–41 equal the
header, and original bytes 42–1599 equal the payload. Both splitting and reconstruction
used this single relation. Verus then proved all 21 system obligations.

At the [system-specification gate](session-transcript.md#assistant-final_answer-21), the
developer saw the deployment-order schema, HLR-19 property, well-formed type check,
generated proof crate, 21/0 Verus result, concrete byte predicates, requirements
reconciliation, and removal of stale generated property files. After approval, W1's
[generation and assurance gate](session-transcript.md#assistant-final_answer-22) added
compile checks for the Rx and MAVLink scaffolds, confirmed the 1950 ms schedule,
rechecked the system proof, and showed that Driver, TxFirewall, and VMM behavior and
interfaces were unchanged. Only then did the developer authorize W2.

## 4. W2: implement and verify RxFirewall as a separate security boundary

W2 began with a synchronization precondition: the approved model had to be well formed,
the generated crate had to reflect it, and the project's test/coverage machinery had
to exist. The preflight found `hamr/microkit/bin/build.cmd` missing. Rather than bypass
the coverage gate, the agent used the workflow's build-script setup procedure and
recorded the late precondition as documentation/workflow friction.

### What changed in RxFirewall

By the [implementation update](session-transcript.md#assistant-commentary-45), each of
the four input lanes had three explicit outcomes:

1. pass an allowed ARP or non-ArduPilot UDP frame directly to the corresponding VMM
   output;
2. recognize GCS-to-ArduPilot UDP, split the 1600-byte frame into its 42-byte header and
   1558-byte payload arrays, attach consistent length metadata, and send the atomic pair
   to MavlinkFirewall; or
3. produce no output for inbound TCP, malformed network framing, bad lengths, or other
   disallowed traffic.

The implementation reused and strengthened `firewall_core` parsing. A strong Verus
postcondition connected its executable classification result to the generated GUMBO
policy. Tests covered positive routing, negative cases, lane isolation, empty input,
round-trip copying, and direct calls to the generated GUMBOX postcondition functions.

### Testing caused a developer-directed design improvement

At the [CompDev testing gate](session-transcript.md#assistant-final_answer-23), the
agent reported 12 passing Rx tests, complete application and GUMBOX coverage, and clean
preliminary verification. The developer asked for the implementation to use
`firewall_core` rather than duplicating lower-level packet logic. Intuitively, the
request sought one authoritative parser and one set of protocol facts that both the
existing firewall and the new routing behavior could share and verify. Duplicate
parsers would have created semantic drift and a larger trusted surface.

The revision made `firewall_core` parse Ethernet, ARP, IPv4, and UDP; enforce the IPv4
and UDP length relationships; extract ports and declared length; and provide facts from
which RxFirewall could prove its route decision. It also triggered regression tests and
proofs in both crates. The developer then requested two specification refactors:

- [decompose `valid_udp_frame`](session-transcript.md#user-29) into named predicates for
  minimum UDP header length, UDP/IPv4 length agreement, and overall well-formedness;
- add named specifications for `UdpRepr::parse` results—source port, destination port,
  declared length, and valid declared length.

These were not cosmetic changes. They aligned executable parser guarantees with the
model-level vocabulary and made traceability between bytes, parser results, routing
policy, and proof obligations reviewable. Each revision reran `firewall_core` tests,
RxFirewall tests, coverage, and both Verus layers. The developer closed the refactoring
sequence with [approval](session-transcript.md#user-31).

### What “the only remaining trusted boundary” meant

The verification rerun reported 40 verified `firewall_core` obligations and 21 verified
RxFirewall obligations with zero errors. As explained in the
[verification update](session-transcript.md#assistant-commentary-48) and
[formal sign-off](session-transcript.md#assistant-final_answer-24), the only non-logging
`external_body` was the mechanical fixed-array `split_frame` copy.

`external_body` tells Verus to trust a function body while checking callers against its
contract. That is a real trust boundary; it is not equivalent to proving the loop. But
the workflow made it small and visible. Its postcondition specified exact byte-for-byte
copying, application tests exercised it, reconstruction round trips checked it, and
GUMBOX oracles evaluated the contract behavior. Thus the assurance claim was not “all
Rust is proved.” It was the more precise claim that all policy and control flow was
verified, with one explicit, mechanically constrained copy boundary remaining trusted.

The [W2 wave gate](session-transcript.md#assistant-final_answer-28) summarized the
security behavior, 12 passing tests, complete application/GUMBOX coverage, 61 combined
verified obligations, and the trusted-copy boundary. The developer approved the wave
before MavlinkFirewall development started.

## 5. W3: contract/implementation co-engineering for MavlinkFirewall

The [start of W3](session-transcript.md#assistant-commentary-55) again required
model/code synchronization. This is more than configuration hygiene. In a generated,
contract-woven system, editing an old scaffold can yield locally compiling code whose
API assumptions no longer correspond to the approved model. The workflow therefore
made synchronization a precondition to implementation.

### A genuine component-contract mismatch was found before coding

Inspection found that MavlinkFirewall assumed only that its incoming pair had valid
array lengths. Its output API, however, required any reconstructed frame to be a valid
IPv4/UDP frame. A well-formed MAVLink message paired with an arbitrary 42-byte header
would therefore be required by the pass-through guarantee to produce an output that
the output contract prohibited. This was not an implementation bug; the implementation
did not yet exist. It was an inconsistency at the producer/consumer specification
boundary.

The agent explained the issue at the
[contract-design audit](session-transcript.md#assistant-commentary-56) and proposed a
loop back. The developer authorized it. The resulting
[contract revision gate](session-transcript.md#assistant-final_answer-29):

- added `valid_ipv4_udp_header_payload_pair`;
- required valid Ethernet, IPv4, and UDP framing;
- required IPv4 length, UDP length, and `payload_length` to agree;
- strengthened RxFirewall's HLR-18 output guarantees;
- added matching HLR-18 MavlinkFirewall input assumptions;
- included the predicate in MAVLink well-formedness; and
- reran the AP-1 through AP-9 audit, which found no issues.

This is specification/proof/implementation co-engineering in a compact form. The
desired implementation exposed a proof obligation; the obligation revealed a weak
interface contract; the authoritative model was corrected; and downstream artifacts
were regenerated instead of patching generated code around the inconsistency.

The model update triggered the full dependency chain: SysML type checking, contract
reaudit and developer approval, HAMR regeneration with the previously approved options,
inspection of preserved editable regions and generated reports, refresh of woven
GUMBOX/Verus interfaces, rebuilding the system proof, and model/code synchronization
before CompDev resumed. The [regeneration result](session-transcript.md#assistant-final_answer-30)
confirmed that the corrected HLR-18 handshake had propagated into generated artifacts.

### MavlinkFirewall implementation and evidence

The implemented firewall treated its generated policy as the decision authority. On
each lane it:

- rejected malformed or length-inconsistent v1/v2 framing;
- rejected both command message IDs carrying the prohibited command;
- emitted nothing for no input or rejected input; and
- reconstructed an allowed raw Ethernet frame exactly from the pair.

Tests included manual examples, direct GUMBOX oracle checks, property-based cases,
all-lane cases, signed/unsigned v2 framing, malformed lengths, blacklist variants, and
exact reconstruction. Coverage iteration added initialization and lane-specific
malformed cases. At the [coverage outcome](session-transcript.md#assistant-final_answer-31)
the agent reported ten passing tests, 100% `initialize` and `timeTriggered` coverage,
and 36/36 GUMBOX functions plus 240/240 lines. At the
[verification outcome](session-transcript.md#assistant-final_answer-32), Verus reported
14 verified obligations and zero errors, with the reconstruction boundary constrained
by exact postconditions. The developer approved both gates.

### Aggregate verification caught a shared-library regression—not another contract mismatch

After MavlinkFirewall completed, the workflow moved into the W3 aggregate/system pass.
The [transition](session-transcript.md#assistant-commentary-67) reran the HLR-19 system
proof, affected component tests, and sequential component verification rather than
assuming individually approved crates still composed with the changed shared library.

The failure described at [the aggregate regression](session-transcript.md#assistant-commentary-69)
can look like misaligned component contracts, but it was a different problem. Tightening
the shared UDP parser caused `EthFrame::parse` to reject the entire IPv4 representation
when the UDP subframe was malformed. The unchanged TxFirewall proof expected a valid
IPv4 header to remain recognizable even if its nested UDP payload was invalid. In other
words, a shared implementation abstraction had become too coarse: “malformed UDP” was
being represented as “not IPv4 at all.”

The agent added an explicit `InvalidUdp` protocol result. That representation preserved
the proven fact that the outer frame was IPv4, kept malformed UDP non-routable and
fail-closed for RxFirewall, and restored TxFirewall's existing proof. No GUMBO component
contract or component application iteration was required, which is why the subsequent
[system gate](session-transcript.md#assistant-final_answer-34) could report Rx 21,
MAVLink 14, Tx 16, and system 21 verified obligations with zero errors. This was a
regression-verification success: a change made for one component affected a shared
parser, and the whole-system gate found the impact on an ostensibly unchanged component.

## 6. Integrating the handwritten VMM and building the target

The planned non-impact analysis had predicted that handwritten VMM C would not change.
Developer review found that prediction incomplete: the generated MavlinkFirewall-to-VMM
queues existed, but the VMM's `get_FirewallRx` function did not consume them. Beginning
with the [VMM integration request and response](session-transcript.md#assistant-final_answer-35),
the agent added declarations for all four filtered queue getters and empty checks. For
each lane, `get_FirewallRx` now reads the direct RxFirewall queue first and, if it is
empty, reads the corresponding MavlinkFirewall queue. This preserves lane correspondence
and the existing one-frame-per-lane behavior while allowing filtered traffic to reach
the guest.

The developer then supplied the Microkit SDK path. The agent discovered two further
integration facts:

- Rust seL4 host checks needed the SDK's `include` directory via
  `SEL4_INCLUDE_DIRS`, not the board directory via `SEL4_PREFIX`;
- the handwritten `custom.mk` predated the new component and omitted its images, queue
  object, and build/link rules.

Host driver tests remained unsuitable because x86 compilation encountered AArch64
inline assembly, and its unchanged Verus source had pre-existing logging-macro issues.
The agent kept those limitations explicit and ran the more meaningful target build. It
updated `custom.mk`, compiled the revised VMM and Rust components for AArch64, obtained
the existing VM image dependency, and produced a 147.98 MiB `loader.img`. The
[VMM/build sequence](session-transcript.md#assistant-final_answer-36) and
[image outcome](session-transcript.md#assistant-final_answer-37) established target
integration, while correctly leaving physical-board traffic acceptance as a separate
gate at the end of the recorded session.

## 7. The assurance stack: what was checked, and what remained trusted

The experiment used several complementary kinds of evidence. None is sufficient alone.

| Layer | Role in this experiment | What it does not prove by itself |
|---|---|---|
| Requirements and ConOps | Capture operational intent, scope, failure behavior, timing, and verification methods with stable IDs. | That the intent is complete or factually correct. |
| SysMLv2 architecture | Defines components, typed ports, four-lane connections, deployment domains, and the formal system boundary. | Correct component behavior. |
| GUMBO contracts | State assumptions, guarantees, fail-closed partitions, reconstruction, and integration handshakes in the model. | That the contracts match stakeholder intent; W4 demonstrates this limitation. |
| HAMR generation | Produces model-consistent APIs, Microkit infrastructure, GUMBOX predicates, attestations, and proof crates. | Correct handwritten application logic or physical deployment behavior. |
| GUMBOX tests and coverage | Execute model-derived pre/postcondition oracles against examples, negative cases, property cases, and all lanes. | Independence from the model; a mistaken contract can produce a mistaken oracle. |
| Verus component verification | Proves Rust functions satisfy their specifications for all modeled inputs, subject to explicit trusted bodies. | Properties absent from the specification or behavior beyond trusted boundaries. |
| Integration and system VCs | Check producer/consumer handshakes and the composed four-lane absence property across the schedule schema. | Hardware, VM, driver, or network-environment behavior not modeled. |
| Target build and hardware test | Check generated/handwritten integration and real deployed behavior. | The universal guarantees supplied by formal proof. |
| Developer audit points | Validate intent, improve clarity and traceability, accept bounded residual trust, and authorize progression. | Automated exhaustive analysis; this is why the machine checks are also needed. |

The GUMBOX oracles were particularly useful because they made contracts executable and
testable, including direct specification-audit cases that did not depend only on the
application's chosen test path. Verus strengthened this evidence by checking universal
obligations rather than only sampled executions. The system proof then reasoned about
the cross-component property instead of inferring composition from locally passing
components.

There is also a common-mode risk: generated tests and generated proof obligations can
share a mistaken source contract. The workflow mitigated—not eliminated—that risk with
recorded sketch provenance, human requirements review, anti-pattern audits, named
requirement traceability, concrete negative/near-miss tests, independent implementation
inspection, and hardware acceptance. The later offset correction shows why these
layers matter.

## 8. Where agents saved developer time

The developer supplied policy decisions, reviewed artifacts, requested refactorings,
provided an environment path, and approved or rejected gates. Between those decisions,
the agent autonomously performed work that would otherwise require substantial manual
coordination:

- baseline and impact analysis across requirements, models, contracts, generated code,
  schedule, Rust crates, VMM C, and build files;
- production of ConOps, requirement sets, the data dictionary, and stable trace links;
- SysMLv2 model edits and repeated type checks;
- GUMBO contract construction, anti-pattern auditing, and integration verification;
- supervised HAMR regeneration and editable-region reconciliation;
- static schedule and Microkit build updates;
- Rust implementation and refactoring in two firewalls and their shared parser;
- construction of unit, property, negative, lane, GUMBOX, and regression tests;
- coverage collection and gap-driven iteration;
- component and system Verus runs, diagnosis, and proof-driven revisions;
- VMM integration, SDK diagnosis, and target image construction; and
- continuous workflow-status and evidence bookkeeping.

The value is not simply that each edit happened faster. The agent kept the artifact
stack synchronized after changes. When a contract changed, it knew that generation,
tests, component verification, integration checks, and system proofs might all become
stale. When a shared parser changed, it reran unchanged dependents. This coordination
is a major source of hidden cost and risk in traditional model-based and assurance-heavy
development.

The measured session and code-generation report show the scale of automation, but they
do not establish a precise human counterfactual. The effort report identifies 14,180
lines of generated artifacts across Rust infrastructure, C infrastructure, build
configuration, Microkit configuration, woven contracts, test infrastructure, and proof
code. Its labor estimates are explicitly uncalibrated. The defensible conclusion is
therefore qualitative: one developer was able to direct and audit a broad, multi-artifact
assurance workflow in a single concentrated session; the exact labor multiplier needs
controlled comparative experiments.

## 9. Friction and opportunities to improve HAMR-agent-context

The framework did not hide weaknesses in its own ecosystem. It exposed and recorded
them. The detailed findings appear in the reports on
[workflow design](01-workflow-and-skill-design.md),
[HAMR tooling](02-hamr-codegen-and-tooling.md),
[documentation](03-documentation-and-tool-use-guidance.md), and
[agent environment](04-agent-harness-and-environment.md).

The most consequential friction observed in this story was:

- **Quantified array relations:** HAMR crashed on a natural cross-array copy contract.
  Abstract predicates plus downstream concrete Verus/test obligations were an effective
  workaround, but the tool should support the idiom or diagnose a supported equivalent.
- **Proof locality:** Logika required array bounds inside helper predicates rather than
  deriving them from callers. Documentation should teach the proof-modular form.
- **Integration evidence:** the documented `integration_constraints/` directory was not
  produced, leaving console output as the durable evidence source.
- **System-property syntax and status:** `NoSend` was invalid at composition scope, and
  a diagnostic appeared with successful process status. Workflow automation should
  understand both language scopes and semantic diagnostics.
- **Proof-crate generation and naming:** composition placement had to match the selected
  generation root, while emitted crate naming differed from the guide.
- **Workflow dependency ordering:** W1 system verification needed concrete shared
  predicate semantics that the contract workflow had assigned to later CompDev work.
- **Regeneration preconditions:** `build.cmd` was missing even though this was considered
  regeneration rather than first generation.
- **Editable/generated integration:** `microkit.system` markers and the handwritten
  `custom.mk` did not automatically acquire the new component.
- **Host/target mismatch:** driver host tests reached target-specific assembly; the
  target image build was a more appropriate check, but the workflow should distinguish
  these environments earlier.
- **Truthful closure:** at transcript end the workflow still had an external hardware
  gate. A workflow should converge to one explicit pending acceptance item rather than
  leave several nested rows ambiguously in progress.

These are useful experimental outcomes, not reasons to abandon the approach. Agentic
workflows make latent documentation and tool-contract assumptions executable; when
those assumptions fail, the failure becomes observable evidence that maintainers can
repair.

## 10. Epilogue: what happened after the recorded session

The transcript ended with a successfully built image but no recorded physical ZCU102
traffic test. Later repository evidence in the
[`CR-01 change report`](../reports/CR-01-add-mavlink-firewall.md) records that the
developer attested manual hardware acceptance on August 24 and approved CR-01 closure.

More importantly, the developer corrected the four HLR-19 command-field offsets after
the original three-wave work. Because `MavlinkPayload` begins at the MAVLink magic byte,
the correct locations were:

| Message | MAVLink v1 | MAVLink v2 |
|---|---:|---:|
| `COMMAND_INT` (75) | bytes 33–34 | bytes 37–38 |
| `COMMAND_LONG` (76) | bytes 34–35 | bytes 38–39 |

This did not invalidate the value of the earlier formal verification; it clarified
exactly what that verification had and had not established. The proofs had shown that
the system enforced the modeled predicates. Human requirements validation then found
that four modeled byte locations did not express the intended protocol rule.

The framework treated the correction as a material change, added W4, and propagated it
through the affected stack:

- component requirements and the data dictionary were corrected without changing
  stable intent IDs;
- GUMBO predicates gained corrected offsets and safe-access length guards;
- the model was type checked and the Mavlink contract was reaudited with zero findings;
- HAMR regenerated executable policy, GUMBOX functions, and system proof artifacts;
- all four blacklist fixtures were corrected;
- new near-miss tests demonstrated that values placed only at the superseded offsets no
  longer caused a drop;
- MavlinkFirewall tests, coverage, and 14 Verus obligations passed;
- the 21-obligation system proof passed again; and
- aggregate Rx/MAVLink/Tx evidence and non-impact checks were reviewed before final
  approval.

The W4 episode may be the most important assurance lesson in the experiment. Formal
methods are trustworthy oracles relative to a specification; they do not make
stakeholder intent self-validating. A rigorous agentic workflow must therefore support
iteration in both directions: model-to-code automation and developer-discovered
requirement corrections back through models, generators, tests, and proofs.

CR-02, a later logging change also recorded in the current workflow status, is outside
the scope of this CR-01 narrative.

## 11. Implications for DoD program management and technical evaluation

This experiment suggests several changes in how agent-assisted critical-system work
should be funded, evaluated, and governed.

First, progress should be measured through evidence maturity, not the apparent speed or
volume of code production. The meaningful milestones in this session were an approved
requirement baseline, a well-formed and reviewed architecture, non-vacuous contract
integration, passing executable oracles, discharged component and system proof
obligations, a target image, and hardware acceptance. These are reviewable outcomes
that can be compared across teams and agent harnesses.

Second, acquisition artifacts can become active controls rather than documents produced
for a later review. Stable requirement IDs appeared in GUMBO guarantee names, generated
test oracles, verification evidence, and the final change report. When the HLR-19
offsets changed, that traceability identified the affected artifacts and supported a
bounded W4 instead of a broad, intuition-driven retest.

Third, agent autonomy increases the importance of interface contracts. Agents can
implement large amounts of local behavior quickly, which makes an underspecified
boundary more—not less—dangerous. The Rx-to-MAVLink handshake defect was found because
the workflow checked what a producer guaranteed against what a consumer and its output
API required. Technical evaluations should therefore ask whether an agentic workflow
performs non-vacuous composition checks and dependency-aware regression, not merely
whether every component passes its own tests.

Fourth, formal methods become more practical when agents absorb their operational
overhead. The developer did not have to manually invoke and correlate every type check,
GUMBOX test, coverage report, component proof, and system VC after each revision. The
agent did that repeatedly and brought bounded evidence to the developer. This can make
formal assurance usable during ordinary iteration rather than only as a specialist
activity near program completion.

Finally, residual trust must remain visible. The fixed-array `external_body`, the
common-mode risk between a model and its generated oracle, missing hardware evidence at
session end, and tool/documentation gaps were all material facts. A credible DoD
assurance argument should state such boundaries and assign closure responsibility,
rather than convert a collection of green automated checks into an undifferentiated
claim that the system is “formally verified.”

## 12. Why this was not “vibe coding”

“Vibe coding” delegates implementation to a model and judges the result primarily by
whether it appears to work. This experiment used a different control structure:

1. **Versioned change provenance was established.** The sketch, baseline, developer
   answers, and plan were recorded.
2. **Ambiguities blocked progress.** The agent could not invent security-policy choices
   about payload boundaries, validation, TCP, or fail-closed behavior.
3. **Models remained authoritative.** Architecture and contracts changed before derived
   artifacts, and regeneration restored synchronization after every model correction.
4. **Autonomy was bounded into waves.** The agent worked extensively within each wave,
   but the developer approved requirements, architecture, contracts, system properties,
   coverage, verification, and wave completion.
5. **Evidence was plural.** Type checks, anti-pattern audits, non-vacuous integration
   checks, executable contract oracles, coverage, component proofs, system proofs,
   target builds, and hardware acceptance addressed different failure modes.
6. **Negative and non-impact claims were checked.** TCP and malformed traffic had to
   drop; empty lanes had to stay empty; unchanged Tx and driver behavior had to remain
   unaffected; superseded offsets later had to be demonstrated as near misses.
7. **Residual trust and friction were visible.** The array-copy `external_body`, missing
   integration artifacts, host-driver limitation, and manual hardware dependency were
   reported rather than absorbed into a generic “success.”
8. **A mistaken specification caused a new governed wave.** The workflow did not defend
   its earlier output; it re-planned, regenerated, retested, reverified, and sought new
   approval.

For DoD development, this suggests that the human role changes but does not disappear.
Developers spend less time manually propagating a decision through dozens of artifacts
and more time defining operational intent, reviewing abstractions, challenging proof
boundaries, and accepting evidence. Agents can act as high-throughput engineering
operators, but only inside a framework that makes authority, assumptions, synchronization,
and evidence explicit.

The most promising outcome is therefore not autonomous code generation in isolation.
It is a human-agent engineering discipline in which formal models organize the system,
generation makes the model consequential, tests and proofs act as continuously rerun
oracles, and audit points reserve consequential decisions for accountable developers.
