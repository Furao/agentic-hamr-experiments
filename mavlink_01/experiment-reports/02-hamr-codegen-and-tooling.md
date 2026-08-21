# Category 2 — HAMR codegen and tooling

Assessment of model tooling, code generation, integration checking, builds, tests, and proofs.

Severity: 🔴 blocker · 🟠 moderate · 🟡 minor · 🟢 positive.

---

## HAMR-CODEGEN-01 — Generated outputs supported strong downstream assurance 🟢

**Scope.** `hamr`.

**Evidence.** `hamr/microkit/reporting/codegen_report_sysml.json:10-18` records the Microkit invocation, `Success`, and empty warning/error arrays. `reports/workflow-status.md` records 12 Rx tests, 10 MAVLink tests, 100% application/GUMBOX coverage, 40+21 Rx-related Verus checks, 14 MAVLink checks, 21 system checks, and zero verification errors. Transcript lines 7969-7997 record successful creation of a 147.98 MiB `loader.img`.

**Impact.** HAMR regeneration preserved editable regions and produced artifacts that compiled into the target image while enabling component and system proof evidence.

**Root cause.** The generated Microkit/Rust structure, GUMBOX oracles, and proof crates were paired with workflow-mandated regeneration, test, coverage, and Verus checks.

**Recommendation.** HAMR maintainers should preserve the codegen report/attestation interfaces and add a compact aggregate manifest linking generated artifacts to test, coverage, and proof results.

**Evidence limit.** Successful generation, host-side checks, and image construction do not establish correct behavior on physical ZCU102 hardware.

---

## HAMR-GUMBO-01 — Quantified cross-array contracts crashed the array-index rewriter 🟠

**Scope.** `hamr`.

**Evidence.** Transcript line 1434 records exit code 1 and `java.lang.Error: Infeasible: i,i` from `ArrayIndexRewriter.pre_langastExpIdent`; line 1439 identifies the trigger as quantified cross-array copying. `reports/workflow-status.md` records the workaround under `CompGUMBOSpec(RxFirewall).2` and later concrete copy relations in CompDev/system proofs.

**Impact.** A natural concrete security contract could not be expressed at the model-contract stage, forcing an abstract predicate and deferring concrete evidence to generated Verus code and tests. This adds trusted-specification surface and workflow iteration.

**Root cause.** The observed HAMR GUMBO array-index rewriter did not handle the quantified relation shape used for two indexed arrays.

**Recommendation.** HAMR tooling should accept and normalize same-index quantified cross-array relations, or emit a supported diagnostic with a documented equivalent idiom and regression test for this contract.

**Evidence limit.** This run isolates one expression shape; it does not establish which HAMR versions or all quantified-array variants are affected.

---

## HAMR-INTEGRATION-01 — Integration verification omitted its documented evidence directory 🟡

**Scope.** `hamr`.

**Evidence.** Transcript lines 2223-2250 show `Integration constraints verified!` but `find: ‘integration_constraints’: No such file or directory`. `reports/workflow-status.md` records 32 instantiated checks passing and explicitly notes the missing directory.

**Impact.** The pass was observable in console output, but the expected durable per-constraint artifacts were unavailable for later audit and automation.

**Root cause.** Either the integration checker did not emit the documented directory for this invocation/version or the guidance did not match actual output behavior.

**Recommendation.** HAMR should always emit a machine-readable integration result directory/report when verification succeeds and document its path; the workflow should fail the evidence-collection step if that artifact is absent.

**Evidence limit.** The run proves absence in this workspace after the command, not whether an undocumented output location or disabled option existed.
