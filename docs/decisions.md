# OSRI decisions and plan changes

Created: 2026-12-21 21:53 IST
Last updated: 2026-12-25 11:15 IST

Status: `proposed` (waiting for the user), `accepted`, `rejected`.

## How to change the plan

1. Add an entry here with date and time.
2. Once accepted, update plan.md, stages.md, analysis.md, context_for_next_agent.md and README.md wherever affected.
3. Set "Last updated" in each changed file and add a worklog.md entry listing them.

| ID | Date and time | Decision | Reason | Status | Files affected |
| --- | --- | --- | --- | --- | --- |
| D-001 | 2026-12-21 21:53 IST | Keep handover records in these .md files, with date and time on every entry | User's instruction | accepted | all |
| D-002 | 2026-12-21 21:53 IST | Build checkpoint and resume (group G) before the baseline (group K); plan.md has resume at stage 7 | Kaggle sessions end after about 12 hours accepted 2026-12-23 11:04 IST (user: "ok do them accordingly"). plan.md stage table reordered: 3 Resume, 4 Data, 5 Baseline, 6 Dashboard, 7 Compare; first version is now stages 1 to 7 | plan.md, stages.md, analysis.md, context_for_next_agent.md |
| D-003 | 2026-12-21 21:53 IST | Apply fixes P1-P5 from analysis A-005 to plan.md | Remove contradictions | accepted 2026-12-23 11:04 IST (same message). Applied: P1 model family list; P2 GLU/SwiGLU switch is Surgery (new stage R10); P3 loss per byte in Comparing runs; P4 validation is always plain cross-entropy; P5 curve tolerance written down in stage 2 | plan.md, stages.md, analysis.md |
| D-004 | 2026-12-23 11:07 IST | All records live in the `docs/` folder of the repository. Deliver them to the user as one zip, never as many separate files | User's instruction ("put it in a folder") | accepted | all docs; README.md |
| D-005 | 2026-12-23 11:07 IST | Stages A01 (needs the user's answer) and A04 (needs the user's laptop) may stay open while later stages that do not depend on them go ahead. Rule 2 in stages.md is read as "do not start a stage before the stages it depends on have passed" | These two stages cannot be done by the agent alone | accepted | stages.md, context_for_next_agent.md |
| D-006 | 2026-12-23 11:07 IST | Add `tools/stage.py` to update stage status, the Done count and the worklog with one command. It is not a plan stage | Hand-editing 321 rows invites mistakes | accepted | stages.md, worklog.md, context_for_next_agent.md |
| D-007 | 2026-12-23 11:08 IST | Change the pass test of A07 from `cargo build` to `cargo metadata --no-deps` | Tested: cargo build fails on a workspace with no members, by design | accepted (agent, small fix) | stages.md |
| D-008 | 2026-12-23 11:27 IST | The code and docs live on GitHub at https://github.com/TAE-L/OSRI (remote `origin`, branch `main`). The agent pushes when needed, at least after each finished group | User's instruction ("push it to this repo when u need") | accepted | context_for_next_agent.md |
| D-009 | 2026-12-23 11:37 IST | Add a teaching layer: plain-language explanation for every setting and every warning, shown in the app, with its own stages | User's purpose statement: teach in depth how things work and why they break (analysis A-011) | accepted 2026-12-24 09:13 IST (user: "yep start"). Applied: plan.md Goal paragraph and Teaching layer section; stages.md group HH with 11 stages | plan.md, stages.md, analysis.md, context_for_next_agent.md |
| D-010 | 2026-12-25 11:15 IST | Add an AI agent interface: one `control` crate of typed operations, with three front ends (browser, JSON command line, MCP server). Guardrails: permission levels, budgets, folder rule, dry run, audit log with actor, honest-experiment verdicts, untrusted-text marking. New groups II, JJ, KK (43 stages); group L now needs II | User asked for AI to use the system through tool calls instead of the GUI, and left the plan-or-stages choice to the agent ("its your call") | accepted (agent, by the user's delegation; the user can veto) | plan.md, stages.md, analysis.md, context_for_next_agent.md |

