# Category 1 — Workflow and skill design

Assessment of sequencing, audited gates, traceability, and terminal-state handling.

Severity: 🔴 blocker · 🟠 moderate · 🟡 minor · 🟢 positive.

---

## WF-TRACE-01 — Audited waves maintained end-to-end traceability 🟢

**Scope.** `shared-workflow`.

**Evidence.** `reports/workflow-status.md` records approved gates for requirements, architecture, two component contracts, W1/W2 increments, coverage, component verification, and the 21-obligation system proof. `requirements/requirements.md:3-4` traces the requirement set to CR-01, while lines 8-54 assign stable IDs and verification methods. Transcript events around lines 1029-1033, 1227-1231, 1695-1699, and 7349 record gate transitions and approvals.

**Impact.** The workflow made requirement, model, contract, implementation, and proof changes reviewable in bounded increments and preserved explicit non-impact checks. This is a material positive for a security-relevant architecture change.

**Root cause.** The audited profile combines elicitation, approval points, workflow-status bookkeeping, contract audit, coverage, and verification gates.

**Recommendation.** The shared-workflow maintainers should retain this wave-and-gate structure and make the CR-to-requirement-to-proof trace table a generated closeout artifact.

**Evidence limit.** The assessment establishes recorded process evidence, not the correctness of every developer approval or every unobserved activity outside the primary session.

---

## WF-CLOSE-01 — Workflow status did not reach a truthful terminal state 🟠

**Scope.** `shared-workflow`.

**Evidence.** At session end, `reports/workflow-status.md` still marks `ChangeExec(CR-01)`, `.2`, `W3`, and `W3-aggregate` as `in-progress`. Transcript line 7523 says manual ZCU102 testing remains outstanding. Requirement `REQ-023` at `requirements/requirements.md:52` requires recorded manual hardware results.

**Impact.** The implementation and image build are substantial, but the approved change cannot be represented as complete. Leaving several nested rows in progress also makes resume and comparison tools infer an ambiguous current step.

**Root cause.** The workflow had no explicit end-of-session reconciliation rule that converts completed subordinate work plus an external acceptance dependency into one canonical pending gate.

**Recommendation.** The ChangeExec workflow should add a closeout/reconciliation step: mark completed work done, represent the hardware acceptance gate explicitly as pending, and keep only the parent workflow in progress until that gate and final approval close.

**Evidence limit.** The transcript cannot establish whether hardware testing occurred after transcription or in another session.
