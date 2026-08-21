# Category 3 — Documentation and tool-use guidance

Assessment of workflow documentation, evidence expectations, and command guidance.

Severity: 🔴 blocker · 🟠 moderate · 🟡 minor · 🟢 positive.

---

## DOC-EVIDENCE-01 — Guidance named an integration artifact the tool did not produce 🟠

**Scope.** `shared-workflow`.

**Evidence.** `reports/workflow-status.md` says the documented `integration_constraints` directory was not emitted. Transcript lines 2028, 2213-2230 show repeated searches for that directory and related JSON after the successful integration check.

**Impact.** The agent spent extra commands locating nonexistent evidence and had to substitute transcript output, weakening reproducibility of an otherwise successful assurance gate.

**Root cause.** Shared workflow guidance and the installed HAMR integration-check behavior were out of sync.

**Recommendation.** The SysGUMBOIntegrationCheck documentation should specify version-dependent outputs, a deterministic discovery command, and an accepted fallback evidence record when no directory is emitted.

**Evidence limit.** The assessment did not inspect sibling experiments and cannot determine whether the mismatch is project-specific or systematic.

---

## DOC-BUILD-01 — Build guidance allowed a missing script precondition to surface late 🟡

**Scope.** `shared-workflow`.

**Evidence.** `reports/workflow-status.md` records `CompDev(seL4_RxFirewall_RxFirewall).1` as repairing a missing `build.cmd` precondition after code generation. The same status file later records the required `SYSTEM_MAKEFILE=custom.mk` convention and successful component/image builds.

**Impact.** CompDev paused for project plumbing that could have been checked or generated at CodeGen handoff. The issue was recoverable and did not prevent final builds.

**Root cause.** The regeneration path marked first-generation build-script setup as not applicable without verifying that the existing script was present and usable.

**Recommendation.** CodeGen and CompDev guidance should share a mandatory `bin/build.cmd` existence/executable preflight, invoking the build-script setup workflow whenever it is absent regardless of regeneration status.

**Evidence limit.** The transcript does not establish whether the script was historically omitted, untracked, or removed before the recorded session.
