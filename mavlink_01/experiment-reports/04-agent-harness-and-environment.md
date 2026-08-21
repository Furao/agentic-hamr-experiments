# Category 4 — Agent harness and environment

Assessment of Codex policy friction, metrics observability, command shape, and external environment limits.

Severity: 🔴 blocker · 🟠 moderate · 🟡 minor · 🟢 positive.

## Friction inventory

- **Confirmed sandbox failures:** none in schema-v2 `friction.sandbox_failures`.
- **Requested escalations:** none in `friction.escalation_requests`; consequently there are no observable approval outcomes. This does not prove that invisible UI prompts never occurred.
- **Policy/configuration observed:** Codex `on-request`, `workspace-write`, network disabled, collaboration mode `default` (`session-metrics.json`, `friction.observed_policy_settings`).
- **Dynamic-shell heuristic candidates:** 52. Marker occurrences are 39 `compound_command` and 15 `variable_expansion` (some commands have both). These are prompt candidates only, not observed prompts or denials. Typical shapes combine several read-only inspections or expand `SIREUM_HOME`.
- **Concrete command-shape fix:** issue one tool invocation per logical command and pass resolved executable paths/working directories directly where practical. For trusted recurring HAMR commands, configure narrowly scoped allow rules rather than relying on compound shells.
- **Epistemic limits:** metrics cover only the primary development session; subagents are excluded. There are 309 parser-coverage warnings because custom orchestration frequently embedded non-literal nested shell arguments, so nested shell/friction coverage is incomplete. Reasoning records and actual billed cost are also unavailable.

---

## CODEX-SANDBOX-01 — No confirmed sandbox or escalation friction was measured 🟢

**Scope.** `codex`.

**Evidence.** `session-metrics.json` contains empty `friction.sandbox_failures`, `friction.escalation_requests`, and `friction.observable_approval_outcomes` arrays under the observed on-request/workspace-write policy. All recorded development tool work proceeded without a confirmed sandbox denial.

**Impact.** The configured writable workspace was sufficient for this local HAMR workflow, and no measured approval round trip interrupted the run.

**Root cause.** Project and HAMR-context paths were available within the configured workspace policy, and the commands used did not produce a confirmed restricted-operation failure.

**Recommendation.** Codex environment owners should retain scoped workspace write access for the experiment and context repositories; add narrow command approvals only if future hardware/network tooling requires them.

**Evidence limit.** Empty observed arrays do not prove invisible prompts were absent, and parser warnings make nested command coverage incomplete.

---

## CODEX-METRICS-01 — Non-literal orchestration obscured shell-friction measurement 🟠

**Scope.** `codex`.

**Evidence.** `session-metrics.json` reports 309 `parser_coverage_warnings`, repeatedly stating that `tools.exec_command` arguments were not JSON literals and nested shell coverage is incomplete. It reports 52 dynamic-shell heuristic candidates, while `scope.subagent_activity` is `excluded`.

**Impact.** Sandbox and prompt-friction totals are lower-confidence than dialog/token totals, limiting comparisons across harnesses and preventing firm claims about nested commands.

**Root cause.** Codex orchestration wrapped shell calls in dynamically composed JavaScript rather than statically decodable JSON literals supported by the transcript adapter.

**Recommendation.** Codex and the transcription adapter should emit structured nested tool-call records directly. Until then, agents should use literal tool arguments where possible and the assessment pipeline should report decoded-call coverage as a percentage.

**Evidence limit.** The warning count includes repeated warnings and one missing observed result; it is not a count of sandbox failures, prompts, or distinct affected commands. Subagent activity is excluded.

---

## ENV-HARDWARE-01 — Physical ZCU102 acceptance evidence was unavailable 🟠

**Scope.** `environment`.

**Evidence.** Transcript line 7523 records manual ZCU102 testing as outstanding. `requirements/requirements.md:52` requires allowed/blocked/malformed/four-lane/outbound hardware cases. The image build succeeded (`reports/workflow-status.md`, `ChangeExec(CR-01).W3-image`), but no hardware procedure, captures, or results appear in the assessed artifacts.

**Impact.** REQ-023 and the final ChangeExec acceptance gate remain open despite successful host-side testing, proofs, and image construction.

**Root cause.** The session had the SDK/build environment but no observable connected-board execution or recorded hardware-test assets.

**Recommendation.** The project environment should provide a versioned ZCU102 test procedure, traffic corpus, capture script, board/serial access instructions, and a result template; ChangeExec should resume at that single gate.

**Evidence limit.** This assessment cannot determine whether a board was physically available or whether testing occurred outside the normalized session.
