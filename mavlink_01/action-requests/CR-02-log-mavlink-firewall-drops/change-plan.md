# Change Plan – CR-02 Log MAVLink Firewall Drops

| Field | Value |
|---|---|
| **Change ID** | CR-02 |
| **Title** | Log MAVLink firewall message drops |
| **Status** | Executed |
| **Approved by / date** | Developer / 2026-08-24 |
| **Target project** | `mavlink_01` / `open_platform` |
| **Baseline** | `25f0491ba5b63707db107e540841200c1979b405`; surveyed 2026-08-24 |
| **Sketch (provenance)** | `sketch.md` |
| **Profile** | audited |

## 1. Change Summary

Emit an Info-level diagnostic whenever `MavlinkFirewall` receives a message on a
lane and its policy drops that message. The diagnostic will identify the input lane;
allowed messages continue to be forwarded and missing input remains silent. This is
a component implementation and test change only: filtering policy, contracts,
architecture, schedule, and requirements remain unchanged.

## 2. Sketch Provenance and Clarifications

- Sketch: `sketch.md` — archived verbatim and not edited
  (`change-development.md` §2).
- Clarifications obtained from the developer on 2026-08-24:
  1. The current committed state is the intended baseline.
  2. Use one wave.
  3. The developer approves the plan; no external review is required.
  4. Standard CompDev testing and full branch coverage are sufficient.
  5. Verification is limited to the MAVLink firewall component.
  6. Requirements documents need no update and no files or components are frozen.
  7. The standard change report is sufficient.
- No rapid-profile assumptions were applied.

## 3. Baseline (§3)

- `reports/workflow-status.md` records CR-01 ChangeExec as still in progress at its
  W3 aggregate, though the MAVLink component's CompDev workflow is complete: ten
  tests passed, application and GUMBOX coverage reached 100%, and Verus discharged
  14 obligations with zero errors.
- The SysML model and generated GUMBO contracts define four MAVLink input lanes.
  Each lane drops blacklisted commands and malformed messages by requiring no output;
  logging is outside those functional contracts.
- The editable application file
  `hamr/microkit/crates/seL4_MavlinkFirewall_MavlinkFirewall/src/component/seL4_MavlinkFirewall_MavlinkFirewall_app.rs`
  calls `filter_and_reconstruct` independently for each lane. Its four `None` result
  branches are empty, so policy drops are silent.
- The component already initializes a seL4-compatible logger at Info level and has
  an external-body `log_info` wrapper used by initialization.
- Existing tests cover blacklisted and malformed drops on all lanes, allowed
  forwarding, and no-input behavior, but do not observe log records.
- The working tree has no tracked modifications. Untracked enclosing-repository
  metadata and generated build/bin directories are excluded from this baseline and
  from CR-02.

## 4. Consistency Findings (§3)

| # | Finding | Class | Resolution |
|---|---|---|---|
| 1 | The request is compatible with the existing fail-closed policy because logging is an additional side effect and does not alter output presence or contents. | note | Preserve all generated compute guarantees and `filter_and_reconstruct` semantics. |
| 2 | A log on every empty result would incorrectly report missing input as a dropped message. | impact | Log only when an input pair is present and policy evaluation returns `None`. |
| 3 | Existing tests prove suppression but cannot distinguish a logged drop from a silent drop. | impact | Add test-only log observation and assertions for dropped, allowed, and absent inputs. |

## 5. Impact Analysis (§4)

### 5.1 Impacted

| Artifact / element | Impact | Addressed in |
|---|---|---|
| MAVLink firewall application | Replace each present-input policy-drop no-op with one lane-specific Info log. | W1 |
| MAVLink firewall tests/test logging support | Capture component log records in tests; assert one record for each policy drop and none for allowed or absent input. | W1 |
| Component verification evidence | Re-run tests, application/GUMBOX coverage, and MAVLink firewall Verus verification. | W1 |
| Change report | Record actual deltas, test/coverage/verification evidence, and non-impact confirmation. | W1 / ChangeExec.4 |

### 5.2 Non-Impact Argument

| Untouched artifact / component | Why unaffected |
|---|---|
| SysML model and generated bridge/GUMBO code | No ports, types, connections, timing, or functional guarantees change. |
| GUMBO contracts and system proof | Logging is not part of the modeled data-flow state; output behavior is unchanged. |
| ConOps, SysReqs, CompReqs, DataDict | The developer scoped this as observability of existing drops, not a policy or externally visible functional requirement change. |
| RxFirewall, TxFirewall, Ethernet driver, VMM | The changed side effect is local to MAVLink firewall drop branches and changes no inter-component data. |
| Static schedule and deployment | No component, period, execution budget, domain, or binary topology changes. |

## 6. Waves (§5)

| Wave | Intent | Invocations | Expected artifact deltas | Verification gate |
|---|---|---|---|---|
| W1 | Add and demonstrate drop diagnostics without changing filtering behavior. | `CompDev(component=seL4_MavlinkFirewall_MavlinkFirewall)` with implementation/test/coverage/verification steps | Editable application and component tests/test logging support; CR-02 change report | All MAVLink firewall tests pass; application and GUMBOX branch coverage remain 100%; MAVLink firewall Verus verification reports zero errors; diff confirms no model/contract/other-component changes. |

One wave matches the developer's requested granularity and leaves the component fully
tested and verified. The audited ChangeExec wave review remains the review boundary.

## 7. Back-Propagation Plan (§7)

| Document | Update | When |
|---|---|---|
| ConOps | None; operational filtering behavior is unchanged. | ChangeExec.3 non-impact check |
| SysReqs / CompReqs | None per developer direction; the change observes fulfillment of existing drop requirements. | ChangeExec.3 non-impact check |
| DataDict | None; no data type or field changes. | ChangeExec.3 non-impact check |

## 8. Risks and Open Questions

1. Per-message logging can increase console volume during sustained hostile traffic.
   The requested behavior is intentionally one Info record per dropped input; the
   change report will note this operational consequence.
2. Test logging uses process-global logger state. Tests must remain serialized and
   install the observer once to avoid races with the existing test logger.
3. Logging helpers remain a Verus external body, consistent with current component
   practice; verification establishes unchanged filtering/output behavior rather than
   properties of the logging backend.

There are no open planning questions.

## 9. Acceptance Criteria and Report Obligations (§8)

- Every present input that `filter_and_reconstruct` rejects emits exactly one
  Info-level diagnostic identifying its lane.
- Allowed inputs are forwarded unchanged and emit no drop diagnostic.
- Missing inputs emit neither output nor drop diagnostic.
- MAVLink firewall tests pass with full application and GUMBOX branch coverage.
- MAVLink firewall Verus verification completes with zero errors.
- No SysML, contract, generated bridge, schedule, requirements, or other-component
  source changes occur.
- Produce `reports/CR-02-log-mavlink-firewall-drops.md` with a predicted-versus-actual
  impact table and evidence for the non-impact argument.

## 10. Review Record

No reviewer decisions remain open; all ChangeScope decisions are recorded in §2.

| ID | Item (ref) | Decision | Rationale | Decided by | Date |
|----|-----------|----------|-----------|------------|------|
| — | No open items | — | — | — | — |

Approved by the developer at ChangePlan.AP1 on 2026-08-24.
