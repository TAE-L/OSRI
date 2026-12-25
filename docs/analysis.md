# OSRI analysis

Created: 2026-12-21 21:53 IST
Last updated: 2026-12-25 11:21 IST

Append new entries at the bottom with date and time. Do not rewrite old ones; add a new entry that says it replaces them.
Web facts below were looked up on 2026-12-21. Recheck them when you reach the stage that depends on them.

## A-001 · 2026-12-21 21:53 IST · Burn 0.22: what differs from the plan's assumptions

- Latest listed release is 0.22.1 (2026-10-20); it needs Rust 1.95 or newer.
- The backend is now chosen at run time through a `Device`, so older tutorials with `Backend` type parameters will not compile.
- LibTorch (burn-tch) and NdArray backends are deprecated. The CPU backend to use is Flex.
- The plan's tch-rs benchmark is still possible by using tch-rs directly. It means writing the model twice (group D).
- Checkpoints use Burn's "burnpack" format; safetensors is available as a feature. Plan: weights in safetensors, optimizer state in burnpack.
- Muon and Lion are already included, so they need not be written. Muon suits weight matrices; biases and embeddings should use AdamW.
- The Burn link in the plan's tech table points to the `burn-remote` crate page, not Burn itself.

Sources: https://burn.dev/books/burn/migrating-to-0.22.html · https://docs.rs/crate/burn-optim/0.22.0/source/README.md · https://github.com/tracel-ai/burn/releases/tag/v0.22.0 · https://zairalabs.ai/guide/libraries/burn/

## A-002 · 2026-12-21 21:53 IST · Largest technical risk: no automatic mixed precision

The plan asks for fp16 on the T4 with automatic loss scaling. A Burn feature request for automatic mixed precision and fp16 gradient scaling (#5696) asks for exactly this (copy read was dated 2026-09-27), and a third-party study of Burn 0.21 found none. So assume we build it ourselves: group E. fp16 without loss scaling can silently lose small gradients.
Recheck the issue at stage E01. If Burn has added it by then, use Burn's version.

Sources: https://github.com/tracel-ai/burn/issues/5696 · https://docs.rs/crate/thrust-rl/latest/source/docs/FP16_FEASIBILITY.md

## A-003 · 2026-12-21 21:53 IST · Kaggle limits (third-party guides, not Kaggle's own page)

- GPU offered: two T4s. The P100 was retired on 2026-09-15.
- About 30 GPU hours a week (varies); one session up to 12 hours; 20 GB kept in /kaggle/working.
- The quota runs while a GPU session is open, so build with the GPU off and reuse the built program (C04, C05).
- Two T4s allow multi-GPU tests (GG02) without renting.
- With 3 seeds per result, a baseline of about 2-3 GPU hours per seed uses 6-9 of the ~30 weekly hours. This is a suggested ceiling, not a plan requirement.

Sources: https://fastero.com/blog/kaggle-gpu · https://gabrubuilds.com/guides/kaggle-free-gpu/

## A-004 · 2026-12-21 21:53 IST · Laptop limits

Known from the user outside the plan: ASUS notebook, i3 11th gen, 8 GB RAM, 256 GB NVMe, Windows. Confirm at A04.
- Assume no NVIDIA GPU until checked; GPU work happens on Kaggle.
- LTO with one codegen unit needs a lot of memory. If a build runs out, use `-j 2` or lighter settings for development builds.
- `perf` is a Linux tool. On Windows use another profiler, or profile on Kaggle. Whether Nsight Systems runs inside Kaggle is not verified.

## A-005 · 2026-12-21 21:53 IST · Problems found in the plan (not yet changed in plan.md)

**Status: P1-P6 resolved on 2026-12-23 11:04 IST (see A-008).**

| No. | Problem | Suggested fix |
| --- | --- | --- |
| P1 | Settings table lists families as transformer, MLP, CNN, RNN, state-space; the family table also has Hybrid, RWKV, Custom | Use the family table's list |
| P2 | Activation is marked Restart, but GLU and SwiGLU change the weight shapes | Mark switching to or from them as Surgery |
| P3 | Loss per token cannot be compared between different tokenizers | Also report loss per byte (stage I05) |
| P4 | Label smoothing and loss weights would change the validation number | Validation always uses plain cross-entropy (J01) |
| P5 | "Nearly the same curve" has no number | Set a tolerance at F12; GPU runs may not be bit-identical |
| P6 | The baseline (stage 4) comes before resume (stage 7), but Kaggle sessions end | Build resume first (see decisions.md D-002) |
| P7 | No build stage for playground, sweeps, dataset creator, post-training, testing, scaling and more | Added as groups in stages.md |

## A-006 · 2026-12-21 21:53 IST · Scope

375 stages. Groups A to M plus II are the first product version (162 stages). Build those before looking at the rest. No time estimate is given: it depends on hours per week, which is not known yet.
The pass tests written in stages.md beyond those in the plan are proposals and can be tightened.

## A-007 · 2026-12-23 10:59 IST · Correction: bf16 had no stage
The plan lists bf16 as a precision option. The first version of stages.md had no stage for it. Added E07. The T4 has no bf16 support, so E07 only has to work on CPU or a newer GPU and must refuse cleanly on a T4. Total is now 320 stages (A-006 updated).

## A-008 · 2026-12-23 11:04 IST · D-002 and D-003 applied
The user accepted both decisions. Changes made:
- P6/D-002: plan.md now builds resume before the baseline. Plan stage order is 1 Tiny, 2 Recording, 3 Resume, 4 Data, 5 Baseline, 6 Dashboard, 7 Compare. The first version is stages 1 to 7. stages.md headings use the new numbers. Stages 8 to 11 keep their numbers.
- P1: Model family list in plan.md now matches the family table.
- P2: Switching to or from GLU/SwiGLU is Surgery. New stage R10 covers it. Total is now 321 (A-006 updated; A-007 said 320 at the time).
- P3: plan.md Comparing runs now requires loss per byte (stage I05 builds it).
- P4: plan.md states validation is always plain cross-entropy (stage J01 builds it).
- P5: plan.md stage 2 asks for a written tolerance (stage F12 builds it).
The unchanged original is kept in plan_original.md.

## A-009 · 2026-12-23 11:08 IST · Where the build runs, and what that means
The agent builds in a cloud Linux container. It is **not** the user's laptop and **not** Kaggle.
- Container: x86_64, 2 CPU cores, 8 GB RAM (8023 MB), no NVIDIA GPU, git 2.43.0, rustc/cargo 1.97.0, rustup 1.28.2, no sccache at start.
- Network: crates.io works. static.rust-lang.org is blocked, so rustup cannot download new toolchains or components. Use only what is installed. Do not pin a toolchain file that asks for a different version.
- GPU stages (C06 onward) and the i3 run (B14) cannot be passed here. They need Kaggle or the laptop, run by the user.
- Timings from this container are not comparable with the laptop or Kaggle. Always record the machine next to a speed number.
- The release profile uses target-cpu=native (A15). A program built on one machine can crash with "illegal instruction" on another CPU. Build on the machine that will run it. Do not copy a built program from the container to the laptop.
- The container has the same RAM as the laptop (8 GB), so a release build here that succeeds is a useful but not final test for A15.

## A-010 · 2026-12-23 11:30 IST · Build times and sccache (measured in the container)
- sccache 0.22.0 installed with `cargo install sccache --locked` (the GitHub download route is blocked here). It lives in ~/.cargo/bin. On the user's laptop, install it the same way.
- It is switched on by `tools/check.sh` when present, and by `export RUSTC_WRAPPER=sccache`. It is deliberately not in `.cargo/config.toml`, so builds work without it.
- Debug build of the `model` crate with Burn: 124 s cold, 15 s after `cargo clean` with a warm cache (128 of 128 cache hits). It does not cache the project's own incremental crates.
- Release build of the same with fat LTO: 252 s, largest process 1450 MB. The `model` crate does not use Burn code yet, so LTO cost will rise once it does. Re-measure at stage B14 and on the laptop.

## A-011 · 2026-12-23 11:37 IST · The user's answers: purpose (A01, part) and laptop facts (A04)
**Purpose, in the user's words:** "OSRI gives a platform for anybody to test, research and make AI or use AI no matter their system constraints or knowledge. It will teach in depth how things work and why things break. May also be used to make models."
Still missing for A01: the list of 3-5 likely users to interview.

**What this adds to the plan:** the plan has no teaching layer. "Teach how things work and why things break" suggests a plain-language explanation for every setting and every warning (loss spike, invalid numbers, dead neurons, unused experts). Proposed as D-009; not applied.

**Laptop (pasted by the user, 2026-12-23):**
- CPU: Intel Core i3-1115G4, 2 cores, 4 logical processors.
- Graphics: Intel UHD only, no NVIDIA GPU. All GPU work stays on Kaggle.
- Free space on C: 13,756,067,840 bytes (about 12.8 GiB).
- RAM: the number was missing from the paste. 8 GB is the user's earlier statement and is still unverified.

**Consequences:**
- Disk is a hard limit. In the container the Burn debug build folder is 1.2 GB and the Cargo download cache 0.8 GB. A release build and the Rust and C++ tools add several GB more. Keep `target/` small (`cargo clean` after experiments) or point `CARGO_TARGET_DIR` at another drive.
- The laptop has 2 cores like the container, so container build times are a fair guide for it, though the i3 may be slower.
- "No matter their system constraints" matches this laptop: CPU-only and low-disk use must keep working, not only the Kaggle GPU path.

## A-012 · 2026-12-24 09:13 IST · D-009 applied: teaching layer
The user accepted D-009. Added plan.md section "Teaching layer" and a goal sentence taken from the user's purpose statement. Added group HH (11 stages) to stages.md. Total is now 332 in 34 groups (A-006 updated). Groups A to M are still 146 stages and are still the first product version. From HH02 on, every new setting or warning must ship with its explanation entry.
Note: an earlier commit, "docs: apply D-009 teaching layer (group HH, 331 stages)", was made by mistake with only plan.md and stages.md changed, and its message and the Total line in stages.md said 331. The correct total is 332. Fixed in the following commit.

## A-013 · 2026-12-25 11:15 IST · AI agent interface: why this design (D-010)
**Request (user, 2026-12-25):** let AI use the system through tool calls so it need not use the GUI; plan how it works and update the plan or stages.

**Choice:** write each action and question once, as a typed operation in a `control` crate. Browser, command line and MCP are thin front ends over it. Rejected: (a) an MCP server only, which leaves agents without MCP unserved and the GUI as a second code path; (b) screen-scraping or driving the browser, which is slow and fragile; (c) letting an agent run arbitrary shell commands, which cannot be budgeted or audited.

**Why it fits the plan:** the plan already requires the trainer to work without the interface, and the recorder to hold everything. The control layer sits between them and every client. It also makes the GUI easier to test, because the screen's actions become ordinary function calls.

**Build order:** group II (read-only core) comes before the dashboard group L, so the server is built on it from the start. Doing it later would mean rewriting the server. Groups JJ (command line JSON and MCP) and KK (actions and guardrails) come after the first product version needs are met.

**Risks and how the stages answer them:**
- An agent can burn the weekly Kaggle GPU quota or the laptop's time: budgets are required to start a run (KK02, KK03, KK14).
- An agent can fool itself or the user about what helped: verdict rules and the 3-seed requirement (KK09 to KK11).
- Text in datasets or model outputs can carry instructions aimed at the agent (prompt injection): results mark such text as untrusted (II02), the agent guide says to treat it as data (JJ06), and the safety review tests it (KK22).
- File access and permissions: folder rule and permission levels (II06, II07), reviewed at KK22.
- Kaggle cannot be driven remotely, so for GPU runs the agent prepares an export and imports the result (KK15). Remote control of a notebook is not planned.

**Facts checked:** a Rust crate named `rmcp` ("Rust SDK for Model Context Protocol", version 3.17.0, Apache-2.0, needs Rust 1.88) exists on crates.io. Whether it is the right choice is decided by stage JJ01, by testing it, not by assumption.

**Counts:** 15 stages in II, 6 in JJ, 22 in KK. Total 375 in 37 groups. First version (A to M plus II) is 162 stages.

## A-014 · 2026-12-25 11:20 IST · First overfit result and release build cost (container, 2 cores)
- Overfit on one fixed batch (4 windows of 32 bytes from samples/tiny.txt, seed 0, AdamW lr 1e-3, 1,073,792 parameters): loss 5.77 at step 1, 2.33 at step 9, 0.051 at step 49, 0.035 at step 99, 0.028 at step 300. Passes the plan's 0.05 target at about step 50. Speed in release: about 33 ms per step (10.1 s for 300 steps).
- The loss settles near 0.028, not 0. Likely causes: AdamW weight decay and the fixed learning rate. Not investigated; it does not affect the pass test.
- Release build of the cli with real Burn code (fat LTO, one codegen unit): 275 s, largest process 1530 MB. Fits 8 GB. This re-measures A15. The laptop figure is still unknown.
- Debug builds of Burn are slow, so long tests are marked `#[ignore]` and run with `tools/check.sh --slow` (release mode).
- Default integer tensors on the flex backend are not i64: reading ids needs `try_into_vec_as::<i64>()`.
- Seeded model init: `device.seed(n)` makes the initial weights repeatable.

## A-015 · 2026-12-25 11:21 IST · Correction to stage counts
A-006 first said groups A to M were 146 stages, and A-013 said 161 with group II. The real numbers are 147 and 162, because stage E07 (bf16) was added after A-006 was written. `python3 tools/progress.py` computes the counts from stages.md and is the source of truth.
