# OSRI work log

Created: 2026-12-21 21:53 IST
Last updated: 2026-12-25 11:21 IST

Newest entry at the bottom.

## W-001 · 2026-12-21 21:53 IST
- Read OSRI-full-plan.md.
- Checked Burn 0.22, fp16 support, tch-rs and Kaggle limits on the web.
- Created README.md, plan.md, stages.md, analysis.md, decisions.md, context_for_next_agent.md, worklog.md.
- Checked by script: all 108 settings rows in the plan map to stages.
- No code written; no stage started.

## W-002 · 2026-12-23 10:59 IST
- Verified plan.md is byte-identical to OSRI-full-plan.md and all 320 stage IDs are unique.
- Found that the plan's bf16 precision option had no stage; added E07 to stages.md.
- Updated totals in stages.md, analysis.md (A-006, new A-007) and context_for_next_agent.md (H-002).

## W-003 · 2026-12-23 11:04 IST
- User accepted D-002 and D-003 ("ok do them accordingly").
- Saved the original plan as plan_original.md. Edited plan.md (family list, GLU/SwiGLU surgery, validation rule, loss per byte, tolerance, stage order 3 Resume ... 7 Compare, stage-range references 1 to 7).
- stages.md: group headings renumbered, added R10, total 321. decisions.md: D-002 and D-003 marked accepted. analysis.md: A-005 marked resolved, added A-008. context_for_next_agent.md: H-003.

## W-004 · 2026-12-23 11:08 IST · Build starts: group A
- Records moved into docs/ (D-004). Added tools/stage.py (D-006). A01 and A04 wait on the user (D-005).
- Entries below are written by tools/stage.py, one line per status change.
- 11:08 IST A02 done: git 2.43.0 already installed
- 11:08 IST A03 done: rustc 1.97.0 and cargo 1.97.0 (needs 1.95 or newer)
- 11:08 IST A05 done: commit 65f143c
- 11:08 IST A01 blocked: needs the user's answer, see context_for_next_agent.md
- 11:08 IST A04 blocked: container facts in analysis A-009; laptop output needed from the user
- 11:08 IST A06 done: docs/ added to the repository
- 11:08 IST A07 done: empty workspace; cargo metadata passes
- 11:08 IST A08 done: crate data builds; 1 test passes
- 11:08 IST A09 done: crate model builds; 1 test passes
- 11:08 IST A10 done: crate train builds; 1 test passes
- 11:08 IST A11 done: crate record builds; 1 test passes
- 11:08 IST A12 done: crate server builds; 1 test passes
- 11:09 IST A13 done: cargo run -p cli prints osri 0.1.0
- 11:09 IST A14 done: folders configs corpora runs with .gitkeep
- 11:09 IST A15 done: release profile lto=fat codegen-units=1; target-cpu=native in .cargo/config.toml; trivial workspace built in 4.6s, peak 171 MB in the container. Re-measure after Burn is added (A16) and on the laptop
- 11:12 IST A16 done: burn =0.22.1 (features std autodiff flex); fresh clone has identical Cargo.lock and builds with --locked
- 11:18 IST A18 done: tools/check.sh runs fmt, clippy, test; passes; fails on bad formatting
- 11:27 IST pushed main to https://github.com/TAE-L/OSRI (D-008)
- 11:30 IST A17 done: sccache 0.22.0: rebuild after clean 15 s vs 124 s cold, 128/128 hits
- 11:37 IST A04 done: laptop pasted by user: i3-1115G4 2 cores 4 threads, Intel UHD only, 13756067840 bytes free on C:. RAM value missing from paste; 8 GB is the user's earlier statement
- 11:37 IST A01 blocked: problem statement received (analysis A-011); list of 3-5 likely users still needed

## W-005 · 2026-12-24 09:13 IST · D-009 applied, group B starts
- D-009 accepted by the user; plan.md, stages.md (group HH), decisions.md, analysis.md (A-012), context updated. Total 332.
- Correction: a first commit applied D-009 only to plan.md and stages.md and said 331; the total is 332 (see analysis A-012). Also restored the A17 row note that a count check overwrote by mistake.
- 09:14 IST B01 done: Device::flex() CPU; 2x3 times 3x2 matmul equals hand-checked [58 64 139 154]
- 09:15 IST B02 done: autodiff on flex: gradient of sum(x*x) equals 2x for two inputs
- 09:15 IST B03 done: read_bytes: byte count equals file size, including non-ASCII text
- 09:15 IST B04 done: input_target_pair: target is the input shifted by one; edge cases return None
- 09:15 IST B05 done: SplitMix64 (matches reference values) and fixed_batch: same seed same batch, different seed differs
- 09:16 IST B06 done: ByteEmbedding: token plus learned position embedding; shape [batch seq 32] test passes; position changes the vector; too-long input rejected
- 09:16 IST B07 done: CausalSelfAttention: changing the last position leaves earlier outputs equal (diff below 1e-6); early change reaches later positions; heads must divide width
- 09:17 IST B07 correction: the B07 commit was made while clippy failed (manual modulo check; my pipeline hid the failure). Fixed with is_multiple_of; check.sh now passes. From here every commit is gated on the check script's exit code.
- 09:17 IST B08 done: FeedForward down(gelu(up(x))): shape test and per-position independence test pass; check.sh exit 0
- 09:17 IST B09 done: Block: pre-norm attention and feed-forward with residuals; shape test and finite non-zero gradients to input and four weight matrices; check.sh exit 0
- 09:18 IST B10 done: Transformer: embedding, 5 blocks, final norm, head; 1,073,792 parameters equals the hand count; logits [batch seq 256]; future byte cannot change earlier logits; check.sh exit 0
- 09:18 IST B11 done: next_byte_loss: equal scores give exactly ln(256) within 1e-4; untrained tiny model loss within 0.6 of 5.545; check.sh exit 0
- 09:19 IST B12 done: train_step with AdamW (lr 3e-3): loss falls on the same batch after one step; enabled burn feature optim (version still pinned =0.22.1); check.sh exit 0
- 11:09 IST B13 done: cli train --file PATH --steps N prints step, loss, time; integration test runs the real program for 3 steps; samples/tiny.txt added (own text, 1143 bytes); check.sh exit 0

## W-006 · 2026-12-25 11:15 IST · AI agent interface planned (D-010)
- Release build of the cli with real Burn code: 275 s, largest process 1530 MB (container, 2 cores). Re-measures A15.
- User asked for AI tool-call access. Added plan.md section AI agent interface, tech row, sixth piece, screen 7, plan stage 12; stages.md groups II, JJ, KK (43 stages), rule 8, group L now needs II; decisions D-010; analysis A-013. Total 375.
- 11:20 IST B14 done: overfit: loss 5.77 to 0.028 in 300 steps, below 0.05 at step 49 (release, container); test is #[ignore], run with tools/check.sh --slow; laptop run still pending

## W-007 · 2026-12-25 11:21 IST · Progress bars
- Added tools/progress.py (user asked for a progress bar). Corrected stage counts (analysis A-015): first version is 162 stages. B14 is done; group B is 14 of 14.
