# Open Platform MAVLink Firewall — Experiment Reports

Findings from one HAMR workflow-evaluation run.

## Run context

- **System:** ZCU102 seL4/Microkit open platform with Rx and MAVLink firewalls protecting inbound ArduPilot traffic.
- **Entry point / profile:** `ChangePlan(CR-01)` followed by `ChangeExec(CR-01)` / audited.
- **Harness / model:** Codex 0.149.0 / `gpt-5.6-sol`.
- **Recorded-session outcome:** Requirements, SysML/GUMBO, code generation, Rust implementation, coverage, Verus proofs, and a 147.98 MiB loader image completed; manual ZCU102 acceptance and overall ChangeExec closure remained outstanding at transcript end. Later CR-01 evidence records manual acceptance, an offset-correction wave, and final closure.
- **Evidence:** `session-transcript.md`, `session-metrics.json`, and `../reports/workflow-status.md`.

## Reports by category

| File | Category | Findings |
|---|---|---|
| [01-workflow-and-skill-design.md](01-workflow-and-skill-design.md) | Workflow and skill design | WF-TRACE-01, WF-CLOSE-01 |
| [02-hamr-codegen-and-tooling.md](02-hamr-codegen-and-tooling.md) | HAMR codegen and tooling | HAMR-CODEGEN-01, HAMR-GUMBO-01, HAMR-INTEGRATION-01 |
| [03-documentation-and-tool-use-guidance.md](03-documentation-and-tool-use-guidance.md) | Documentation and tool-use guidance | DOC-EVIDENCE-01, DOC-BUILD-01 |
| [04-agent-harness-and-environment.md](04-agent-harness-and-environment.md) | Agent harness and environment | CODEX-SANDBOX-01, CODEX-METRICS-01, ENV-HARDWARE-01 |
| [05-experiment-story.md](05-experiment-story.md) | Experiment narrative | End-to-end developer story, audit points, assurance case, friction, and DoD implications |

Severity: 🔴 blocker · 🟠 moderate · 🟡 minor · 🟢 positive.

Machine-readable findings: [assessment-summary.json](assessment-summary.json).
