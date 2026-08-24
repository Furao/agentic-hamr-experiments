# Change Report – CR-02 Log MAVLink Firewall Drops

| Field | Value |
|---|---|
| **Change ID** | CR-02 |
| **Date** | 2026-08-24 |
| **Summary** | Add lane-specific Info diagnostics when the MAVLink firewall drops a present input. |
| **Scope** | Developer-written MAVLink firewall application and tests; workflow/change records |
| **Baseline** | `25f0491ba5b63707db107e540841200c1979b405` |
| **Change plan** | `action-requests/CR-02-log-mavlink-firewall-drops/change-plan.md` |
| **Verification** | 10 targeted tests pass; application and GUMBOX coverage 100%; Verus 14 verified, 0 errors |

## 1. Requirements Changes

No requirements were changed. CR-02 adds diagnostic observability to the existing
drop behavior specified by REQ-012 through REQ-014 and REQ-021; it does not change
which messages are dropped, forwarded, or considered malformed. The developer
explicitly approved requirements non-impact during ChangeScope.

| Requirement IDs | Before | After |
|---|---|---|
| REQ-012, REQ-013, REQ-014, REQ-021 | Existing fail-closed/drop behavior | Unchanged |

## 2. Model Changes

No SysMLv2 model, GUMBO contract, port, type, connection, allocation, timing, or
schedule artifact changed. Model type checking and code generation were not required
for this code-only diagnostic side effect. The current component contracts continue
to constrain output presence and reconstruction, not console logging.

## 3. Code Changes

### 3.1 Auto-Generated Files

None. No code generation was run and no generated bridge or GUMBOX file changed.

### 3.2 Developer-Written Files

| File | Change | Trace |
|---|---|---|
| `hamr/microkit/crates/seL4_MavlinkFirewall_MavlinkFirewall/src/component/seL4_MavlinkFirewall_MavlinkFirewall_app.rs` | Each lane's present-input `None` policy result now calls `log_drop(lane)`; the helper emits `lane N MAVLink message dropped` at Info level. | CR-02 observability of existing REQ-012/013/014/021 drops |
| `hamr/microkit/crates/seL4_MavlinkFirewall_MavlinkFirewall/src/logging.rs` | Added a test-only, mutex-protected record of logged drop lanes and a draining accessor. Production logging configuration is unchanged. | CR-02 test observability |
| `hamr/microkit/crates/seL4_MavlinkFirewall_MavlinkFirewall/src/test/tests.rs` | Added assertions that blacklisted and malformed inputs produce exactly one log for the correct lane, while allowed and absent inputs produce none. | CR-02 acceptance criteria |

The implementation remains in the working tree relative to the baseline commit; no
CR-02 implementation commit was requested or created during this workflow.

## 4. Traceability Matrices

### 4.1 Requirements to Model

| Requirement | Model element | Model file | CR-02 effect |
|---|---|---|---|
| REQ-012/013/014/021 | `MavlinkFirewall` compute guarantees HLR-19 and HLR-22 | `sysmlv2/open_platform/open_platform_Software.sysml` | None; policy remains unchanged |

### 4.2 Model to Code (Auto-Generated)

| Model element | Generated code artifacts | CR-02 effect |
|---|---|---|
| `MavlinkFirewall` ports/contracts | MAVLink firewall bridge API and GUMBOX modules | None |

### 4.3 Requirements to Code (Developer-Written)

| Requirement / request | Code implementation | Code file |
|---|---|---|
| CR-02; observability of REQ-012/013/014/021 | Lane-specific `log_drop` calls on rejected present inputs | `.../src/component/seL4_MavlinkFirewall_MavlinkFirewall_app.rs` |

### 4.4 Requirements to Tests

| Requirement / request | Tests | Test file |
|---|---|---|
| CR-02 dropped-input logging | `all_flash_bootloader_encodings_drop_on_every_lane`; `malformed_framing_and_declared_lengths_drop` | `.../src/test/tests.rs` |
| CR-02 allowed/no-input silence | `allowed_v1_v2_unsigned_and_signed_reconstruct_exactly`; `initialization_and_no_input_emit_nothing` | `.../src/test/tests.rs` |
| Existing GUMBO behavior | Three manual GUMBOX tests, one PropTest, and two specification-audit tests | `.../src/test/tests.rs` |

## 5. Change Process Summary

| Step | Action | Tool/method | Result/artifact |
|---|---|---|---|
| ChangePlan | Archived the direct request, surveyed baseline, analyzed impact, and obtained developer approval. | HAMR ChangePlan, audited | Approved CR-02 plan |
| Implementation | Added one lane-specific Info log to each present-input rejection branch. | CompDev.2 | MAVLink application source |
| Tests | Added deterministic test-only log observation and positive/negative assertions. | CompDev.3 | Existing suite remains 10 tests |
| Test/coverage gate | Ran `../../bin/build.cmd test MavlinkFirewall`. | CompDev.4–.5 | PASS; initialize 5/5 lines, timeTriggered 24/24 lines; GUMBOX 36/36 functions and 240/240 lines |
| Verification | Ran `SYSTEM_MAKEFILE=custom.mk make verus` in the MAVLink firewall crate. | CompDev.6–.7 | 14 verified, 0 errors |
| Scope check | Ran `git diff --check`, reviewed changed paths, and checked protected artifact groups. | ChangeExec W1 gate | Clean diff; no protected artifacts changed |

### Commit History

| Commit | Role |
|---|---|
| `25f0491ba5b63707db107e540841200c1979b405` | Approved planning baseline |
| Working tree | CR-02 plan, implementation, tests, status, and report; not yet committed |

## 6. Impact Confirmation

### Deviations

| Plan prediction | Actual | Explanation |
|---|---|---|
| Application, tests/test logging support, component evidence, and report change | Matched | All deltas fall in those categories. |
| Ten tests and full application/GUMBOX coverage | Matched | 10 pass; initialize/timeTriggered 100%; GUMBOX 36/36 functions and 240/240 lines. |
| MAVLink component Verus verification only | Matched | 14 verified, 0 errors; no unrelated component verification was run as part of the CR-02 gate. |

There were no unplanned implementation or artifact-level impacts.

### Non-Impact Confirmation

| Untouched area | Evidence |
|---|---|
| SysML model, GUMBO contracts, generated bridge, schedule, requirements | `git diff --name-only` over `requirements/`, `sysmlv2/`, generated/protected groups, and the schedule returned no paths. |
| RxFirewall, TxFirewall, Ethernet driver, VMM | The same scoped diff check returned no changed paths in these components. |
| Filtering/output semantics | Existing manual, GUMBOX, property, and specification-audit tests all pass; Verus continues to discharge all 14 MAVLink component obligations. |
| Allowed and missing-input behavior | New assertions confirm allowed inputs forward without a drop record and absent inputs remain silent. |

## 7. Operational Note

The requested one-record-per-drop behavior can produce substantial console traffic
during sustained malformed or prohibited-message input. No rate limiting was added
because it was outside the approved CR-02 scope.
