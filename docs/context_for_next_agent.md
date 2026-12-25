# Context for the next agent

Created: 2026-12-21 21:53 IST
Last updated: 2026-12-25 11:21 IST

Read this first, then stages.md, decisions.md and the latest worklog.md entries. All records are in the `docs/` folder. Give the user records as one zip, not many files (D-004).

## Project

OSRI (Openweight System for Research and Innovation): one app to pick data, set up a model, train, watch and compare runs. Research target: reach the same validation score with 10x less GPU compute than a fixed baseline, over 3 seeds. It is meant as a product, proven small first, then scaled. Stack: Rust, Burn 0.22, Kaggle for GPU work. Full detail: plan.md (the original draft is kept unchanged in plan_original.md).

## The user's standing instructions (given 2026-12-21)

- Stages as small as possible, every single step a stage, and able to work together.
- Keep analysis.md and this file created, updated and maintained, with date and time on every entry.
- When something in the plan changes, change all affected .md files.
- Keep records as if the work will be handed to another agent.
- "Make no mistakes": check facts and test before calling anything done.

## Current state

- Stage: group A finished except A01 and A04 (waiting on the user). 31 of 375 done.
- Code: empty workspace with crates data, model, train, record, server and cli; Burn =0.22.1 pinned; `tools/check.sh` passes (add `--slow` to also run the release-mode overfit test).
- **Next action: B01** (group B, tiny trainer). A01 and A04 stay open until the user answers (see below).
- Waiting on the user: the list of likely users (A01). D-002 and D-003 were accepted and applied on 2026-12-23 11:04 IST.

## Progress

`python3 tools/progress.py` prints progress bars per group, overall, and for the first product version (groups A to M and II). `python3 tools/progress.py B` shows one group.

## Where the code lives

GitHub: https://github.com/TAE-L/OSRI (remote `origin`, branch `main`). First push 2026-12-23 11:27 IST: history up to A18. In a new session the agent may need to be given access to the repository first (the add_repo tool), then `git push origin main`. The remote reports the repo moved to the capitalised name OSRI; the lower-case address still works.

## Needs the user (open items)

- **A01 (partly answered):** the problem statement is in analysis A-011. The user still has to give 3-5 likely users to interview.
- **RAM on the laptop:** the number was missing from the user's paste. Ask once more if it matters (`(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory`).
- **A15 (laptop half), B14, and every stage that says Kaggle or GPU:** the user runs these. See analysis A-009.

- **B14 on the laptop:** the overfit test passed in the container. The user should run step 7 of docs/setup_windows.md on the i3 and report the last line (plan stage 1 asks for the laptop too).

## Facts to remember

- Laptop (A04 done): i3-1115G4, 2 cores / 4 threads, Intel UHD only, about 12.8 GiB free on C:, Windows, 8 GB RAM (unverified). Disk space is tight, see analysis A-011.
- Burn has no automatic mixed precision as far as checked (analysis A-002).
- burn-tch is deprecated; benchmark tch-rs directly.
- Use the Device API of Burn 0.22; do not copy older examples.
- AI agent interface (D-010): groups II, JJ, KK. Rule: from group II on, every action or question is an operation in the `control` crate first; browser, JSON command line and MCP only call it. Group L (dashboard) needs group II.
- Teaching layer (D-009, group HH) is in the plan. From HH02 on, a new setting or warning is not finished without its explanation entry.
- Plan stage order changed on 2026-12-23 11:04 IST: 3 Resume, 4 Data, 5 Baseline, 6 Dashboard, 7 Compare. First version = plan stages 1 to 7 = stages.md groups A to M.

## Before you finish a session

1. Update stage statuses in stages.md and the Done count.
2. Add a worklog.md entry: date and time, what was done, test results, commit ID, what is next.
3. Add analysis.md entries for anything learned.
4. Rewrite "Current state" above and add a handover entry below.

## Handover entries

### H-001 · 2026-12-21 21:53 IST
Planning done: split the plan into 319 stages and created the record files. No code yet. Next: A01.

### H-002 · 2026-12-23 10:59 IST
Re-checked the records. plan.md matches the source file exactly. Added stage E07 (bf16 option) that the first pass missed; total is now 320. No code yet. Next: A01.

### H-003 · 2026-12-23 11:04 IST
Applied D-002 and D-003 as accepted by the user. plan.md, stages.md, decisions.md, analysis.md (A-008) updated; plan_original.md added. New stage R10; total 321. No code yet. Next: A01.

### H-004 · 2026-12-23 11:30 IST
Built group A: stages A02, A03, A05 to A18 are done (A17 last). A01 and A04 wait on the user. Code is pushed to GitHub (D-008). Container facts in analysis A-009, build times in A-010. Next: B01.

### H-005 · 2026-12-23 11:37 IST
User supplied the purpose statement (A01, partly) and laptop facts (A04 done). New decision D-009 proposed (teaching layer). Added docs/setup_windows.md for running the code on the laptop. Next: B01.

### H-006 · 2026-12-24 09:13 IST
User said "yep start": D-009 accepted and applied (group HH added, total 332), and group B started. Next: see the latest worklog entry.

### H-007 · 2026-12-25 11:15 IST
B01 to B13 are done. B14 (overfit one batch) is in progress: the release build of the cli works (4 min 34 s, peak 1.53 GB, so analysis A-010 is updated by this entry). User asked for an AI interface; designed and added as D-010 (groups II, JJ, KK, total 375). Next: finish B14.

### H-008 · 2026-12-25 11:20 IST
B14 done in the container (loss 0.028 after 300 steps, below 0.05 at about step 50). Group B is complete except that the laptop run is pending (see Needs the user). Next: group C (Kaggle and GPU) needs the user to run things on Kaggle; the agent can prepare the files. Agent-side work that does not need Kaggle: group F (config and recording).
