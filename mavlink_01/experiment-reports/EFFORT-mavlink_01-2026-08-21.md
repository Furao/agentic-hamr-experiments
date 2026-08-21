# Effort report — mavlink_01 (2026-08-21)

**UNCALIBRATED MODEL** — modeled values use uncalibrated placeholder rates; every headline is tagged Observed (measured), Modeled (estimated under a named profile/scenario/counterfactual), or Compared (scope-gated). Experiment `mavlink_01`, workflow ChangePlan(CR-01) + ChangeExec(CR-01) (audited profile), harness codex.

## 1. Executive summary

**HAMRvsManual (Modeled).** HAMR generated **14,180 SLOC** of infrastructure, configuration, and assurance artifacts. Hand-building a manual equivalent is modeled at **1,038 h–4,937 h** (**$155,677–$543,106**) across profiles (experienced_sel4, new_to_sel4) and equivalence scenarios (nominal, conservative). This is a *modeled manual-equivalent replacement value*, never a measured net saving.

**HAMR-AGENTvsHAMR (Compared).** Observed agent session: **$31** (list-price equivalent), **2.11 active hours** (139,358 output tokens). Modeled human effort for the same authored artifacts plus tool-running overheads: **241 h–507 h** (**$36,087–$55,794**) by profile. Scope alignment is `partial`; no ratio is rendered.

> **UNCALIBRATED MODEL.** Every modeled number above uses uncalibrated placeholder productivity rates under a named profile, scenario, and counterfactual (§7). Observed values are measured; modeled values are estimates; no calibrated prediction accuracy is claimed.

Authored-artifact composition (Observed SLOC; modeled per profile in §2/§4):

| Artifact type | Counterfactual category | SLOC |
|---|---|---|
| build_script | HAMR-path authored | 514 |
| gumbo_contract | HAMR-path authored | 439 |
| requirements_text | common (both paths) | 348 |
| sysml_model | common (both paths) | 375 |

## 2. Per-workflow-step view

Modeled hours cover developer/agent-authored work plus tool-running overheads on the
HAMR path; generated SLOC appears per step for context but is costed only in §3.
Per-step agent actuals do not exist in Wave 1 — the session total appears once in §6.

| Step | Status | Artifacts | SLOC by provenance | Assurance (Observed) | Modeled hours (experienced_sel4 / new_to_sel4) | Agent actuals |
|---|---|---|---|---|---|---|
| SysPlanAndReq.1 | done | ConOps | gen 0 · auth 139 · unk 0 | — | 12 h / 17 h | — |
| SysPlanAndReq.2 | done | SysReqs | gen 0 · auth 46 · unk 0 | — | 3.8 h / 5.8 h | — |
| SysPlanAndReq.3 | done | CompReqs | gen 0 · auth 43 · unk 0 | — | 3.6 h / 5.4 h | — |
| SysPlanAndReq.4 | done | DataDict | gen 0 · auth 20 · unk 0 | — | 1.7 h / 2.5 h | — |
| SysModeling † | done | SysModel | gen 0 · auth 375 · unk 0 | — | 62 h / 94 h | — |
| SysModeling.5 | done | run sireum tipe and fix trivial findings | — | — | 0.2 h / 0.4 h | — |
| CompGUMBOSpec(*) † | — | CompContracts | gen 0 · auth 206 · unk 0 | — | 69 h / 172 h | — |
| CompGUMBOSpec(ardupilot) † | — | CompContracts | gen 0 · auth 7 · unk 0 | — | 2.3 h / 5.8 h | — |
| CompGUMBOSpec(mavlinkfirewall) † | done | CompContracts | gen 0 · auth 60 · unk 0 | — | 20 h / 50 h | — |
| CompGUMBOSpec(rxfirewall) † | done | CompContracts | gen 0 · auth 72 · unk 0 | — | 24 h / 60 h | — |
| CompGUMBOSpec(txfirewall) † | — | CompContracts | gen 0 · auth 47 · unk 0 | — | 16 h / 39 h | — |
| SysGUMBOIntegrationCheck.1 | done | run Logika integration check and record vacuity/handshakes | — | — | 0.2 h / 0.4 h | — |
| CodeGen.2 | done | GenCode | gen 13,101 · auth 0 · unk 572 | 137 resources (93 regen / 44 once) (report) | 0.5 h / 0.8 h | — |
| CodeGen.4 | n | BuildScript | gen 0 · auth 514 · unk 0 | — | 0.5 h / 0.8 h | — |
| CompDev(*).2 | — | CompImpls | gen 0 · auth 0 · unk 532 | — | 0.0 h / 0.0 h | — |
| CompDev(*).3 | — | CompTests | gen 0 · auth 0 · unk 469 | — | 0.0 h / 0.0 h | — |
| CompDev(ArduPilot).4 | — | run tests with coverage instrumentation and read reports | — | — | 0.0 h / 0.0 h | — |
| CompDev(LowLevelEthernetDriver).4 | — | run tests with coverage instrumentation and read reports | — | — | 0.0 h / 0.0 h | — |
| CompDev(MavlinkFirewall).4 | — | run tests with coverage instrumentation and read reports | — | — | 0.0 h / 0.0 h | — |
| CompDev(RxFirewall).4 | — | run tests with coverage instrumentation and read reports | — | — | 0.0 h / 0.0 h | — |
| CompDev(TxFirewall).4 | — | run tests with coverage instrumentation and read reports | — | — | 0.0 h / 0.0 h | — |
| CompDev(ArduPilot).6 | — | run Verus verification and triage results | — | — | 0.0 h / 0.0 h | — |
| CompDev(LowLevelEthernetDriver).6 | — | run Verus verification and triage results | — | — | 0.0 h / 0.0 h | — |
| CompDev(MavlinkFirewall).6 | — | run Verus verification and triage results | — | — | 0.0 h / 0.0 h | — |
| CompDev(RxFirewall).6 | — | run Verus verification and triage results | — | — | 0.0 h / 0.0 h | — |
| CompDev(TxFirewall).6 | — | run Verus verification and triage results | — | — | 0.0 h / 0.0 h | — |
| SysSchedDef.1 ‡ | done | Schedule | gen 0 · auth 0 · unk 12 | — | 0.2 h / 0.4 h | — |
| SysGUMBOSysSpecCheck † | done | SysSpecs | gen 0 · auth 47 · unk 0 | — | 16 h / 39 h | — |
| SysGUMBOSysSpecCheck.4 | done | SysProofVCs | gen 1,079 · auth 0 · unk 3 | proof crate sys_mavlink_firewall_proof: 1 properties, 14 files (structure) | 0.0 h / 0.0 h | — |
| SysGUMBOSysSpecCheck.5 | done | run the system-proof crate through Verus and triage results | — | — | 1.0 h / 1.5 h | — |
| unattributed § | — | — | gen 0 · auth 100 · unk 339,506 | — | 8.3 h / 12 h | — |

† artifact produced across several steps of this workflow (workflow-only granularity) · ‡ inferred step (file generated earlier, edited here) · § unattributed accounting bucket. Modeled hours are UNCALIBRATED MODEL placeholders.

## 3. HAMR generation value detail (Modeled)

Generated SLOC (Observed): **14,180** across 8 artifact types. Modeled replacement estimates below are UNCALIBRATED MODEL placeholders; the conservative scenario halves the line-equivalence.

| Artifact type | SLOC | experienced_sel4 · nominal | experienced_sel4 · conservative | new_to_sel4 · nominal | new_to_sel4 · conservative |
|---|---|---|---|---|---|
| build_config | 41 | 3.4 h | 1.7 h | 5.1 h | 2.6 h |
| c_infra | 1,841 | 307 h | 153 h | 920 h | 460 h |
| makefile | 3,619 | 362 h | 181 h | 543 h | 271 h |
| microkit_config | 572 | 191 h | 95 h | 763 h | 381 h |
| proof_code | 1,051 | 263 h | 131 h | 1,051 h | 526 h |
| rust_contract_woven | 920 | 230 h | 115 h | 575 h | 288 h |
| rust_infra | 5,011 | 626 h | 313 h | 940 h | 470 h |
| rust_test_infra | 1,125 | 94 h | 47 h | 141 h | 70 h |
| **Total** | **14,180** | **2,076 h ($311,354)** | **1,038 h ($155,677)** | **4,937 h ($543,106)** | **2,469 h ($271,553)** |

Generate-once templates: HAMR supplied **0** template SLOC in 0 files; **0** retained in the final system (counted above), **0** replaced by the developer/agent (counted conservatively as authored work, not as HAMR value).

Unknown-provenance bucket: **341,094 SLOC** — origin unresolved (no compatible template baseline); counted in neither headline story.

## 4. Common-mode artifacts (both counterfactual paths)

These artifacts are authored in both counterfactuals (fixed decision: SysMLv2 models
remain valuable as design/documentation without code generation). Their effort is
displayed for both paths and never counted toward the HAMR generation-value headline.

| Artifact type | SLOC | Modeled (experienced_sel4) | Modeled (new_to_sel4) |
|---|---|---|---|
| requirements_text | 348 | 29 h | 44 h |
| sysml_model | 375 | 62 h | 94 h |
| **Total** | **723** | **92 h ($13,725)** | **137 h ($15,098)** |

## 5. Assurance detail (Observed)

**Tests** (static counts are exact; runtime results derive from workflow-status Notes):

| Component | Defined (static) | Run (notes) | Static = runtime? |
|---|---|---|---|
| ArduPilot | 0 (0 tests.rs + 0 cb_apis.rs) | None passed / None failed | — |
| LowLevelEthernetDriver | 0 (0 tests.rs + 0 cb_apis.rs) | None passed / None failed | — |
| MavlinkFirewall | 0 (0 tests.rs + 0 cb_apis.rs) | None passed / None failed | — |
| RxFirewall | 0 (0 tests.rs + 0 cb_apis.rs) | None passed / None failed | — |
| TxFirewall | 0 (0 tests.rs + 0 cb_apis.rs) | None passed / None failed | — |

| Component | Entrypoint line coverage % | Confidence |
|---|---|---|
| ArduPilot | — | derived |
| LowLevelEthernetDriver | — | derived |
| MavlinkFirewall | — | derived |
| RxFirewall | — | derived |
| TxFirewall | — | derived |

| Component | Verus obligations verified | Errors | Confidence |
|---|---|---|---|
| ArduPilot | None | None | derived |
| LowLevelEthernetDriver | None | None | derived |
| MavlinkFirewall | None | None | derived |
| RxFirewall | None | None | derived |
| TxFirewall | None | None | derived |

**System proof** (structure, exact): crate `sys_mavlink_firewall_proof` — 1 properties (hlr_19_block_flash_bootloader), 14 Rust files, 1,587 lines.
System VCs: — (no SysGUMBOSysSpecCheck.5 row (step deferred or absent)).

Integration check: expected handshakes N=None — **vacuous by design** (zero receiver-side integration assumes; hamr-sysml-patterns.md §2) (notes, derived).

Experiment assessment findings: 10 (2 minor, 5 moderate, 3 positive) — assessment-summary.json, exact.

| Component | Contract-audit findings (CompGUMBOSpec.3) | Confidence |
|---|---|---|
| ArduPilot | None | derived |
| LowLevelEthernetDriver | None | derived |
| MavlinkFirewall | None | derived |
| RxFirewall | None | derived |
| TxFirewall | None | derived |

## 6. Agent session totals (Observed)

| Session metric (Observed) | Value |
|---|---|
| Harness | codex 0.149.0 |
| Models | gpt-5.6-sol |
| Metrics schema / adapter | schema-v2 |
| Tokens (in / out / cache r / cache w) | 1,024,456 / 139,358 / 43,554,048 / 0 |
| Cost | $31 (list_price_equivalent) |
| Active / wall-clock time | 7,596 s / 13,973 s |
| Friction (escalations / dynamic shell / sandbox failures) | 0 / 52 / 0 |

Caveats:

- 309 parser coverage warning(s); friction counts undercounted
- actual billed cost unavailable
- subagents excluded

## 7. Assumptions and data quality

Estimator: `linear_sloc_v1` — calibration status **uncalibrated_placeholder**. Scope: Models coding and unit-debug effort only. Excludes deployment, CI, board bring-up, assurance-case authoring, requirements elicitation meetings, and team coordination overheads.

| Artifact type | SLOC/hour (placeholder) | Rationale |
|---|---|---|
| build_config | 12 | Cargo manifests and toolchain pins; mechanical. |
| build_script | 8 (fixed 0.5 h override) | bin/build.cmd is generated by the setup-build-script skill, which a non-agentic HAMR user also has; modeled as a fixed setup activity (fixed_hours_override), not hand-written SLOC. The SLOC rate is retained only for a manual-path sensitivity discussion. Conservative: understates human effort on the HAMR path. |
| c_infra | 6 | Hand-written seL4/Microkit C bridge, queue, and FFI code: low-level, shared-memory, concurrency-sensitive; embedded-C productivity literature supports single-digit SLOC/h for this class. |
| c_user_code | 8 | C-to-Rust user bridge shims; mechanical but FFI-sensitive. |
| docs | 20 | Narrative documentation. |
| gumbo_contract | 3 | GUMBO state/integration/initialize/compute clauses: formal contract authoring rate. |
| makefile | 10 | Build rules for cross-compiled Microkit images; mostly patterned but fragile. |
| microkit_config | 3 | Microkit system XML (protection domains, memory regions, channels) and schedule slots: dense, error-prone platform configuration. |
| proof_code | 4 | Verus system-proof code (state machines, VCs, lemmas): formal-methods authoring rate; seL4 proof-effort literature is the extreme upper bound. |
| requirements_text | 12 | ConOps/requirements prose and tables with stable IDs; lines-of-prose is a weak proxy — see requirement_items counts for a future per-item rate. |
| rust_app_code | 10 | Application entry-point logic against a typed port API; ordinary verified-application Rust. |
| rust_contract_woven | 4 | Verus contract clauses (requires/ensures) hand-authored on entry points; formal-specification authoring is slow per line. |
| rust_infra | 8 | Hand-written Rust port APIs, FFI bindings, and crate wiring for a no_std target; systems-Rust rate placeholder. |
| rust_test_code | 15 | Hand-written unit/contract/property test bodies; tests are faster per line than product code. |
| rust_test_infra | 12 | Test harness plumbing (port put/get shims, oracle wiring, generators) a manual path would hand-build. |
| sysml_model | 6 | SysMLv2 architecture and data modeling in the HAMR subset. |

| Profile | Rate | Default multiplier | Type multipliers |
|---|---|---|---|
| experienced_sel4 | $150/h | ×1.0 | — |
| new_to_sel4 | $110/h | ×1.5 | c_infra ×3.0, gumbo_contract ×2.5, microkit_config ×4.0, proof_code ×4.0, rust_contract_woven ×2.5 |

- Equivalence scenario **nominal** (factor 1.0): A manual build writes an equivalent of every generated line.
- Equivalence scenario **conservative** (factor 0.5): A hand-built system may need only about half the generated line count (less generality, fewer harness layers).

Counterfactual category assignments (Observed SLOC per category):

| Category | SLOC | By artifact type |
|---|---|---|
| common_both_paths | 723 | requirements_text 348, sysml_model 375 |
| hamr_generated_manual_replacement | 14,180 | build_config 41, c_infra 1,841, makefile 3,619, microkit_config 572, proof_code 1,051, rust_contract_woven 920, rust_infra 5,011, rust_test_infra 1,125 |
| hamr_path_authored | 953 | build_script 514, gumbo_contract 439 |
| unknown_provenance | 341,094 | build_config 159, c_infra 125,296, c_user_code 65, docs 214,119, makefile 144, microkit_config 12, rust_app_code 532, rust_infra 290, rust_test_code 469, rust_test_infra 8 |

Manual-path effort deliberately **not** modeled (the honest asymmetry — these costs exist but are speculative):
- Manual-path behavioral specification and verification effort in place of GUMBO contracts and Verus proofs
- Manual-path test-harness construction and test authoring for hand-built infrastructure
- Manual acquisition of seL4/Microkit platform expertise (protection domains, channels, static schedules)
- Manual integration debugging of hand-written IPC/shared-memory plumbing
- Manual maintenance of consistency between architecture documentation and code

Attribution accounting: **4.9%** of measured SLOC attributed to workflow steps; granularity mix: exact_step 16,518, inferred_step 12, unattributed 339,606, workflow_only 814. 100% of measured SLOC sits in exactly one accounting bucket including `unattributed`.

Data-quality caveats:
- codegen report contains 42 duplicate resource path(s); deduplicated (flags agreed)
- codegen report is PARTIAL: internal status 'Success' is not trusted as a completeness signal; 1232 generated-looking file(s) on disk are absent from the report
- no generation baseline supplied; non-marker content of generate-once files is preserved_origin_unknown
- all effort estimates are UNCALIBRATED MODEL placeholders (calibration_status=uncalibrated_placeholder)

Reproducibility:
- effort-model config SHA-256 `f4818bf48820c984fef3c5ecde38c9940543990e91816a3bbecce8e749618bb4`
- counterfactual config SHA-256 `39507c77cdeb96f70a04159e74beb9ec49a33772ec88b1893daa63265d1eebb9`
- session-metrics source `/home/robertvanvossen/dev/agentic-hamr-experiments/mavlink_01/experiment-reports/session-metrics.json` (schema-v2)
- generation baseline: none (generate-once provenance falls back to preserved_origin_unknown)
- codegen report status **partial** (179 raw / 137 deduped resources; classification mode report_plus_fallback)
- generated timestamp 2026-08-21T15:50:46-04:00 (injectable via --now)
