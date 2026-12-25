# OSRI stages

Created: 2026-12-21 21:53 IST
Last updated: 2026-12-25 11:20 IST
Source: plan.md (revised 2026-12-23 11:04 IST by D-002 and D-003; the original draft is plan_original.md). Plan stage numbers in group headings follow the revised plan: resume is now plan stage 3, so data is 4, baseline 5, dashboard 6, compare 7.
Total: 375 stages in 37 groups. Done: 31.

## Rules

1. One stage is one change with one pass test.
2. Do not start a stage until the stages it depends on have passed: the one before it in its group, and every group under **Needs** (see D-005 in decisions.md for A01 and A04, which wait on the user).
3. Update status with `python3 tools/stage.py ID STATUS [note]`. It also keeps the Done count and the worklog current.
4. After every stage: the project builds, all earlier tests pass, then commit with the stage ID (for example `B07: causal attention`).
5. In **Status** write `todo`, `doing`, `done YYYY-MM-DD HH:MM IST` or `blocked YYYY-MM-DD HH:MM IST`. Add a worklog.md entry each time.
6. A stage that proves too big is split (B07a, B07b). Never renumber or reuse an ID.
7. When a stage fails: go back to the last passing commit; shrink to one batch, one layer, fixed seed; check shapes, input/target alignment, gradients, learning rate; change one thing and record it.
8. From group II on, every new action or question a person can make is an operation in the `control` crate first. The browser, the command line JSON mode and MCP only call it (D-010).

## Milestones

| Milestone | Reached after | What works |
| --- | --- | --- |
| M1 Tiny model learns on laptop | group B | One batch memorised |
| M2 Same on GPU, engine chosen | group D | Kaggle runs, benchmark done |
| M3 Repeatable, resumable runs | group G | Records and resume |
| M4 Baseline fixed | group K | Target loss and GPU hours |
| M5 **First product version** | groups M and II | Text-only studio that shows if a change helped and what it cost |

10x experiments start after M5. Groups after M can be reordered if their **Needs** are met.


## A. Project setup

Needs: nothing

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| A01 | Write the one problem OSRI solves better than existing tools, and list 3-5 likely users to interview | A note in analysis.md with a timestamp | blocked 2026-12-23 11:37 IST (problem statement received (analysis A-011); list of 3-5 likely users still needed) |
| A02 | Install Git | `git --version` prints a version | done 2026-12-23 11:08 IST (git 2.43.0 already installed) |
| A03 | Install Rust with rustup (1.95 or newer) | `rustc --version` shows 1.95+ | done 2026-12-23 11:08 IST (rustc 1.97.0 and cargo 1.97.0 (needs 1.95 or newer)) |
| A04 | Record laptop facts: CPU, RAM, free disk, GPU | Written in context_for_next_agent.md | done 2026-12-23 11:37 IST (laptop pasted by user: i3-1115G4 2 cores 4 threads, Intel UHD only, 13756067840 bytes free on C:. RAM value missing from paste; 8 GB is the user's earlier statement) |
| A05 | Create the Git repository and .gitignore (target, corpora, runs) | First commit exists | done 2026-12-23 11:08 IST (commit 65f143c) |
| A06 | Add the handover .md files to the repository | All files committed | done 2026-12-23 11:08 IST (docs/ added to the repository) |
| A07 | Create an empty Cargo workspace | `cargo metadata --no-deps` succeeds (cargo build refuses a workspace with no members, see D-007) | done 2026-12-23 11:08 IST (empty workspace; cargo metadata passes) |
| A08 | Add crate `data` | Workspace builds and `cargo test` runs | done 2026-12-23 11:08 IST (crate data builds; 1 test passes) |
| A09 | Add crate `model` | Same | done 2026-12-23 11:08 IST (crate model builds; 1 test passes) |
| A10 | Add crate `train` | Same | done 2026-12-23 11:08 IST (crate train builds; 1 test passes) |
| A11 | Add crate `record` | Same | done 2026-12-23 11:08 IST (crate record builds; 1 test passes) |
| A12 | Add crate `server` | Same | done 2026-12-23 11:08 IST (crate server builds; 1 test passes) |
| A13 | Add program `cli` that prints its version | `cargo run -p cli` prints it | done 2026-12-23 11:09 IST (cargo run -p cli prints osri 0.1.0) |
| A14 | Create `configs`, `corpora`, `runs` folders | Present in the repo or created at start | done 2026-12-23 11:09 IST (folders configs corpora runs with .gitkeep) |
| A15 | Add release profile: LTO, one codegen unit; set target-cpu=native | `cargo build --release` succeeds on 8 GB RAM | done 2026-12-23 11:09 IST (release profile lto=fat codegen-units=1; target-cpu=native in .cargo/config.toml; trivial workspace built in 4.6s, peak 171 MB in the container. Re-measure after Burn is added (A16) and on the laptop) |
| A16 | Pin Burn 0.22.x and commit Cargo.lock | A fresh clone builds the same versions | done 2026-12-23 11:12 IST (burn =0.22.1 (features std autodiff flex); fresh clone has identical Cargo.lock and builds with --locked) |
| A17 | Add sccache for development builds | A rebuild reports cache hits | done 2026-12-23 11:30 IST (sccache 0.22.0: rebuild after clean 15 s vs 124 s cold, 128/128 hits) |
| A18 | Add formatting, lint and test script | One command runs all three and passes | done 2026-12-23 11:18 IST (tools/check.sh runs fmt, clippy, test; passes; fails on bad formatting) |

## B. Tiny trainer on the laptop (plan stage 1)

Needs: A

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| B01 | Create a CPU device (Burn flex) and multiply two matrices | Result matches a hand-checked value | done 2026-12-24 09:14 IST (Device::flex() CPU; 2x3 times 3x2 matmul equals hand-checked [58 64 139 154]) |
| B02 | Turn on autodiff and take one gradient | Gradient matches the hand-checked value | done 2026-12-24 09:15 IST (autodiff on flex: gradient of sum(x*x) equals 2x for two inputs) |
| B03 | Read one text file as bytes | Byte count equals file size | done 2026-12-24 09:15 IST (read_bytes: byte count equals file size, including non-ASCII text) |
| B04 | Cut bytes into input and target pairs shifted by one | Unit test on a short string passes | done 2026-12-24 09:15 IST (input_target_pair: target is the input shifted by one; edge cases return None) |
| B05 | Make one fixed batch with a seed | Same seed gives the same batch | done 2026-12-24 09:15 IST (SplitMix64 (matches reference values) and fixed_batch: same seed same batch, different seed differs) |
| B06 | Build the byte embedding and position encoding | Output shape test passes | done 2026-12-24 09:16 IST (ByteEmbedding: token plus learned position embedding; shape [batch seq 32] test passes; position changes the vector; too-long input rejected) |
| B07 | Build causal self-attention | Changing a future byte does not change earlier outputs | done 2026-12-24 09:16 IST (CausalSelfAttention: changing the last position leaves earlier outputs equal (diff below 1e-6); early change reaches later positions; heads must divide width) |
| B08 | Build the feed-forward layer | Shape test passes | done 2026-12-24 09:17 IST (FeedForward down(gelu(up(x))): shape test and per-position independence test pass; check.sh exit 0) |
| B09 | Build one block with normalisation and residuals | Shape and finite-gradient tests pass | done 2026-12-24 09:17 IST (Block: pre-norm attention and feed-forward with residuals; shape test and finite non-zero gradients to input and four weight matrices; check.sh exit 0) |
| B10 | Stack blocks and add the output head (about 1M parameters) | Parameter count printed, near 1M | done 2026-12-24 09:18 IST (Transformer: embedding, 5 blocks, final norm, head; 1,073,792 parameters equals the hand count; logits [batch seq 256]; future byte cannot change earlier logits; check.sh exit 0) |
| B11 | Add cross-entropy loss | Untrained loss is near ln(256) = 5.55 | done 2026-12-24 09:18 IST (next_byte_loss: equal scores give exactly ln(256) within 1e-4; untrained tiny model loss within 0.6 of 5.545; check.sh exit 0) |
| B12 | Add one AdamW step | Loss drops on the fixed batch | done 2026-12-24 09:19 IST (train_step with AdamW (lr 3e-3): loss falls on the same batch after one step; enabled burn feature optim (version still pinned =0.22.1); check.sh exit 0) |
| B13 | Add `cli train` loop printing step, loss and time | Runs for the requested steps | done 2026-12-25 11:09 IST (cli train --file PATH --steps N prints step, loss, time; integration test runs the real program for 3 steps; samples/tiny.txt added (own text, 1143 bytes); check.sh exit 0) |
| B14 | Overfit the one fixed batch | Loss below 0.05 | done 2026-12-25 11:20 IST (overfit: loss 5.77 to 0.028 in 300 steps, below 0.05 at step 49 (release, container); test is #[ignore], run with tools/check.sh --slow; laptop run still pending) |

## C. Kaggle and GPU (plan stage 1)

Needs: B

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| C01 | Verify the Kaggle account and read current GPU, quota and session limits | Numbers and date written in analysis.md | todo |
| C02 | Install Rust 1.95+ inside a Kaggle notebook | `cargo --version` runs | todo |
| C03 | Copy the project to Kaggle | Files present, commit ID printed | todo |
| C04 | Build on Kaggle with the GPU off | Release build succeeds; build time recorded | todo |
| C05 | Save the built program and reuse it in a new session | Second session runs it without rebuilding | todo |
| C06 | Add the CUDA device behind a setting | Matrix test passes on a T4 | todo |
| C07 | Run the tiny trainer on one T4 | Loss below 0.05 | todo |
| C08 | Turn kernel fusion on and off, and time both | Both speeds recorded | todo |
| C09 | Record tokens per second on laptop and T4 | Table in analysis.md | todo |

## D. Backend benchmark (plan stage 1)

Needs: C

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| D01 | Fix a benchmark spec: model, batch, precision, step count, warm-up excluded | Spec file committed | todo |
| D02 | Time the Burn version on the spec | Tokens/s and peak memory recorded | todo |
| D03 | Set up libtorch and tch-rs on Kaggle | A tensor test runs on the GPU | todo |
| D04 | Write the same model directly in tch-rs (not through burn-tch) | Same parameter count | todo |
| D05 | Compare both on identical weights and input | Outputs match within a stated tolerance | todo |
| D06 | Time the tch-rs version on the spec | Tokens/s and peak memory recorded | todo |
| D07 | Choose the engine and write the reason | Entry in decisions.md; plan.md updated | todo |

## E. 16-bit precision and loss scaling

Needs: D

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| E01 | Test which operations work in fp16 with autodiff on a T4 | Support list in analysis.md | todo |
| E02 | Run the forward pass in fp16, keep weights in fp32 | Output close to fp32 output | todo |
| E03 | Add fixed loss scaling and unscaling | Gradients match fp32 within tolerance | todo |
| E04 | Detect invalid gradients and skip that step | A forced overflow leaves weights unchanged | todo |
| E05 | Add automatic scale growth and shrink | Unit test covers both directions | todo |
| E06 | Compare fp16 and fp32 on the overfit test | Both pass; speed and memory recorded | todo |
| E07 | Add bf16 as a precision option; refuse it with a clear message on a GPU that lacks it (T4) | bf16 runs on CPU or a newer GPU if available; T4 run is refused cleanly | todo |

## F. Config and recording (plan stage 2)

Needs: B

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| F01 | Define the TOML config structure | `configs/tiny.toml` loads | todo |
| F02 | Reject bad values with a clear message | Tests for bad inputs pass | todo |
| F03 | Give new fields defaults and add a config version number | An older config file still loads | todo |
| F04 | Take every trainer setting from the config | No hard-coded training values remain | todo |
| F05 | Separate seeds for weights, data and dropout | Changing one seed changes only its part | todo |
| F06 | Create `runs/<id>` with a unique ID | Two runs never share a folder | todo |
| F07 | Save the full config, code version and device in the run | Files present after a run | todo |
| F08 | Define the trainer events (step, loss, time, warning) | Trainer compiles with no server code | todo |
| F09 | Write events on a separate thread in binary form | Training speed change is measured and recorded | todo |
| F10 | Index runs in SQLite | A query lists all runs | todo |
| F11 | Run `cargo run --release -p cli -- train configs/tiny.toml` | Works on laptop and Kaggle | todo |
| F12 | Run one seed twice | Curves nearly the same; tolerance written down | todo |

## G. Checkpoint and resume (plan stages 2 and 3)

Needs: F

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| G01 | Save weights (safetensors) | Reload gives identical outputs | todo |
| G02 | Save optimizer and loss-scaler state | Reload restores them | todo |
| G03 | Save step, random state and data position | Reload restores them | todo |
| G04 | Write checkpoints safely (temporary file, then rename) | A killed run still has a good checkpoint | todo |
| G05 | Add checkpoint interval and number kept | Old ones are removed correctly | todo |
| G06 | Add `cli resume <run>` | Resumed curve matches an unbroken run | todo |
| G07 | Export a run folder as one archive | Archive holds everything needed | todo |
| G08 | Stop a Kaggle run midway, export and continue it | Curve matches an unbroken run closely | todo |
| G09 | Import an exported run on the laptop | It appears in the run list | todo |

## H. Corpus and data pipeline (plan stage 4)

Needs: F

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| H01 | Read all text and code files in one folder | File list and size reported | todo |
| H02 | Record source, licence and date for each corpus; reject unclear rights | Missing licence blocks the import | todo |
| H03 | Fix encoding and remove broken files | Test folder with bad files is handled | todo |
| H04 | Filter junk text | Removed items are listed with a reason | todo |
| H05 | Strip personal data and secrets | Planted test items are removed | todo |
| H06 | Remove exact duplicates | Planted copies are removed | todo |
| H07 | Remove near duplicates | Planted near copies are removed | todo |
| H08 | Split into train, validation and test, then lock validation and test | Same input gives the same split | todo |
| H09 | Search train for test and validation examples and remove them | Planted leak is removed | todo |
| H10 | Write byte-token shards | Decoding gives back the text | todo |
| H11 | Read shards by memory map | Batches match the direct reader | todo |
| H12 | Add shuffle method and buffer | Same seed gives the same order | todo |
| H13 | Add sequence length and stride | Window count matches the formula | todo |
| H14 | Fingerprint the dataset version and write a data card | Any data change changes the fingerprint | todo |
| H15 | Accept several folders with mix weights | Samples match the mix within 2 points | todo |
| H16 | Add background prefetch | GPU waiting time is measured before and after | todo |
| H17 | Measure data loading rate on Kaggle | Tokens/s recorded with shards | todo |

## I. Tokenizer

Needs: H

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| I01 | Put the byte tokenizer behind a tokenizer interface | Old tests still pass | todo |
| I02 | Train BPE on a sample of the training split only | Vocabulary file is reproducible | todo |
| I03 | Add special tokens | Encode then decode returns the text | todo |
| I04 | Freeze the tokenizer and store its fingerprint in shards and runs | A mismatch is rejected | todo |
| I05 | Report loss per byte as well as per token | Byte and BPE runs can be compared | todo |
| I06 | Add a tokenizer viewer command | Shows tokens for a given text | todo |

## J. Optimizer, schedule and loop controls

Needs: E, G, H

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| J01 | Add evaluation on the locked validation set with plain cross-entropy | Same checkpoint gives the same number | todo |
| J02 | Add evaluation interval and batch count | Events show validation at those steps | todo |
| J03 | Add SGD with momentum and Nesterov | Overfit test passes | todo |
| J04 | Add AdamW settings and weight decay exclusions | Excluded layers are not decayed | todo |
| J05 | Add constant, linear and cosine schedules with warmup and minimum | Printed rates match the formulas | todo |
| J06 | Add step and one-cycle schedules | Same test | todo |
| J07 | Add gradient clipping by norm and by value | Clipped norm is within the limit | todo |
| J08 | Add gradient accumulation | Matches one large batch within tolerance | todo |
| J09 | Add dropout (embedding, attention, feed-forward) | Off during validation | todo |
| J10 | Add initialisation choices and residual scaling | Printed weight spread matches the choice | todo |
| J11 | Add maximum steps, epochs or tokens | Run stops at the limit | todo |
| J12 | Add early stopping | Stops on a test curve | todo |
| J13 | Stop on invalid numbers or loss spike | Forced fault stops the run with a warning | todo |
| J14 | Check that one batch can be memorised before a long run | A broken model blocks the long run | todo |
| J15 | Estimate memory before a run and warn | Too-large config warns first | todo |
| J16 | Add a GPU time budget | Run saves and stops at the budget | todo |
| J17 | Add length bucketing | Padding share is measured; skip if windows are fixed length | todo |

## K. Baseline (plan stage 5)

Needs: I, J

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| K01 | Import TinyStories through the data pipeline | Data card and licence recorded | todo |
| K02 | Run short trials to fix size, batch and learning rate | Choices and results in analysis.md | todo |
| K03 | Estimate GPU hours for 3 seeds against the weekly quota | Fits the budget; written down | todo |
| K04 | Freeze the baseline config, data fingerprint and hardware | Entry in decisions.md | todo |
| K05 | Run seed 1 | Curve and checkpoint saved | todo |
| K06 | Run seed 2 | Same | todo |
| K07 | Run seed 3 | Same | todo |
| K08 | Set the target validation loss and GPU hours to reach it | Numbers and seed spread recorded | todo |
| K09 | Add the final-test lock | Test set cannot be read during training | todo |

## II. Control API core, read-only (D-010)

Needs: G, J (events). Group L needs this group: every server endpoint calls the `control` crate.

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| II01 | Create crate `control` with the operation interface: name, description, typed JSON input and output, level (read, write, spend) | One example operation, `version`, runs through it | todo |
| II02 | Define the standard result and error format: ok or error, stable error codes, a message, a hint on what to try, and a flag marking text that came from datasets or models | Every error kind has a test; errors never panic | todo |
| II03 | Generate a JSON schema for every operation's input and output | `cli schema` prints all schemas; a test fails if an operation has none | todo |
| II04 | Add the actor to every call: person, ai:NAME or script | The actor appears in the record of a test call | todo |
| II05 | Add the audit log: time, actor, operation, inputs and result status for every call, kept in SQLite | Log rows match a scripted sequence of 5 calls | todo |
| II06 | Add permission levels (read, write, spend) per session; default is read-only | A read-only session is refused a write operation with a clear code | todo |
| II07 | Add the folder rule: file paths only inside the project folders | `../` and absolute paths outside the project are refused | todo |
| II08 | Operation `list_settings`: every setting with options, default and change kind (Live, Restart, Surgery, New) | Output matches the settings tables in plan.md (checked-in list compared by a test) | todo |
| II09 | Operation `validate_config`: returns every problem at once | A bad config lists each problem with its field | todo |
| II10 | Operations `list_runs` and `get_run` (config, status, data fingerprint) | Results match SQLite | todo |
| II11 | Operation `get_metrics`: series name, step range, at most N points | Values match the run files | todo |
| II12 | Operation `get_events`: warnings, setting changes with steps, checkpoints | Order and steps match the log | todo |
| II13 | Operations `list_corpora` and `describe_corpus` | Results match the data cards | todo |
| II14 | Add `cli call OPERATION --json INPUT` that prints the standard result as JSON | Same output as calling the operation directly | todo |
| II15 | Add `cli tools` that lists operations with descriptions and schemas | Lists every operation | todo |

## L. Server and dashboard (plan stage 6)

Needs: K, II

Every endpoint added here calls the `control` crate. Nothing is implemented only in the server (D-010).

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| L01 | Start an axum server bound to localhost only | Page loads in the browser | todo |
| L02 | Serve the list of runs | Matches SQLite | todo |
| L03 | Serve a saved run's metrics | Chart data matches the file | todo |
| L04 | Draw loss with uPlot | Values match saved numbers | todo |
| L05 | Draw learning rate, speed and time left | Same | todo |
| L06 | Stream live events over WebSocket | New points appear during a run | todo |
| L07 | Send pause and resume commands to the trainer | Run pauses and continues correctly | todo |
| L08 | Change learning rate live | Log shows the change at the right step | todo |
| L09 | Log every change with its step number | Visible in the run file and chart | todo |
| L10 | Show sample outputs on the training screen | Samples refresh at the set interval | todo |
| L11 | Run the trainer with the server closed | Training works unchanged | todo |

## M. Compare (plan stage 7): first product version

Needs: L

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| M01 | Record wall time, tokens/s, tokens seen and peak memory per run | Present for every new run | todo |
| M02 | Estimate FLOPs | Matches a hand count on a tiny model | todo |
| M03 | Save outputs for fixed test prompts | Present per checkpoint | todo |
| M04 | Show setting differences between runs | A one-setting change shows exactly one line | todo |
| M05 | Overlay loss against steps and tokens | Curves match each run | todo |
| M06 | Overlay loss against time and FLOPs | Same | todo |
| M07 | Show compute needed to reach the target | Matches a manual calculation | todo |
| M08 | Refuse to credit a cause when several settings differ | Says "cause unknown" | todo |
| M09 | Warn when data fingerprint, tokenizer or hardware differ | Warning appears | todo |
| M10 | Group seeds and show the spread | 3 baseline seeds shown as one group | todo |
| M11 | Run one full experiment: change one setting, 3 seeds, decide | Written result in analysis.md | todo |

## JJ. AI connection: JSON command line and MCP (D-010)

Needs: II

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| JJ01 | Pick the MCP route: test the Rust MCP SDK `rmcp` against a small hand-written JSON-RPC server on the same operation; record the choice | Entry in decisions.md with the test result | todo |
| JJ02 | Create crate `mcp`: a server over stdio that exposes every operation as a tool | A scripted client lists the tools and calls `version` | todo |
| JJ03 | Map the standard errors to MCP tool errors a model can read | Bad input gives a readable error, not a crash | todo |
| JJ04 | Add `cli mcp` to start the server, and document the one-line setup for an AI client | The documented line starts a working server | todo |
| JJ05 | Connect a real AI client: it lists runs and reads metrics through MCP | Transcript saved in docs/ (needs an AI client; the user or the agent connects it) | todo |
| JJ06 | Write docs/agent_guide.md: the tools, the safe order of calls, untrusted text, budgets | A new agent following it can answer "which run was best?" | todo |

## KK. Agent actions and guardrails (D-010)

Needs: JJ, L, M. Also: KK01 needs Q; KK12 needs N; KK13 needs HH02; KK19 needs H; KK20 needs R.

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| KK01 | Operation `estimate_cost`: parameters, memory, FLOPs per step, time per step on a named device | Parameter count equals the built model's | todo |
| KK02 | Operation `start_run` (config, GPU-hour budget, seed): returns the run ID at once and runs in the background | Status is visible through `get_run` while it runs | todo |
| KK03 | Refuse `start_run` without a budget or above the session's spending limit | Both refusals are tested | todo |
| KK04 | Operations `stop_run`, `pause_run`, `resume_run` | State changes are logged with the actor | todo |
| KK05 | Operation `set_live` for Live settings only, logged with the step and the actor | An AI's learning rate change shows in the log at the right step with actor ai | todo |
| KK06 | Refuse `set_live` for Restart, Surgery and New settings and name the operation to use instead | Error names the right path | todo |
| KK07 | Operations `checkpoint_now` and `list_checkpoints` | Files exist and match the list | todo |
| KK08 | Operation `compare_runs`: differing settings, curve summary, time to target | Numbers match the Compare screen | todo |
| KK09 | Verdict rule: "cause unknown" when more than one setting differs; "no clear gain" when the gain is within the seed spread | Both cases are tested | todo |
| KK10 | Operation `propose_experiment` (hypothesis text, one changed setting, baseline, seeds) | Rejects two changed settings and fewer than 3 seeds | todo |
| KK11 | Operation `run_experiment`: schedules all seeds inside the budget and returns one result with a verdict | A toy experiment on the tiny model returns a verdict | todo |
| KK12 | Operation `generate` (checkpoint, prompt, sampling settings) with a cap on new tokens | Output repeats with the same seed | todo |
| KK13 | Operation `explain` (setting or warning) returning the teaching-layer text | Same text as the browser shows | todo |
| KK14 | Operation `budget_status` and enforcement of the weekly compute budget | A start over budget is refused | todo |
| KK15 | Operations `export_run` and `import_run` for moving runs to and from Kaggle | Round trip gives an identical run | todo |
| KK16 | Rate limit and call-size limit per session | Excess calls get a clear retry error | todo |
| KK17 | Operation `wait_for_event` with a timeout, so an agent need not poll | Returns when a forced warning happens | todo |
| KK18 | Dry-run flag on every write and spend operation | A test shows no state change in a dry run | todo |
| KK19 | Operations `add_corpus` and `build_shards`, licence required | A missing licence is refused | todo |
| KK20 | Operation `branch_run` (surgery spec) | Parent run is untouched | todo |
| KK21 | Agent activity screen: the audit log in the browser (actor, operation, time, result) | Rows match the audit log | todo |
| KK22 | Safety review: list what an agent can and cannot do, then try on purpose to break the folder rule, the budget and the permissions | Report in analysis.md; every attempt is refused | todo |

## HH. Teaching layer (D-009)

Needs: M (HH08 also needs W, HH10 also needs Q). From HH02 on, every new setting or warning added in any stage must add its explanation entry in the same stage.

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| HH01 | Write the explanation format: what it does, too high or too low, how to see it in the app | A template and one example entry load without error | todo |
| HH02 | Write explanation entries for every setting built so far | A test fails if any setting has no entry | todo |
| HH03 | Make that test run in tools/check.sh | check.sh fails when a setting lacks an entry | todo |
| HH04 | Show the explanation next to a setting in the browser | Text appears for a chosen setting | todo |
| HH05 | Write explanations for each warning (loss spike, invalid numbers, memory risk), with likely causes and what to try | Every warning type has an entry | todo |
| HH06 | Show the warning explanation on the Training screen | A forced loss spike shows its text | todo |
| HH07 | Build the "why did this break" view: warnings, setting changes with steps, checkpoints in one list | A forced failure shows the chain of events | todo |
| HH08 | Explain each network view with what healthy and unhealthy look like | Every view has text | todo |
| HH09 | Explain Compare results in plain words, including "cause unknown" | Text shown beside the result | todo |
| HH10 | Write a short "how it works" page for each model family built | One page per family | todo |
| HH11 | Ask the user or a new reader to read the explanations and note what is unclear | Notes recorded in analysis.md | todo |

## N. Playground and generation

Needs: M

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| N01 | Generate greedily from a checkpoint in the command line | Output is repeatable | todo |
| N02 | Add temperature and top-k | Tests on a fixed distribution pass | todo |
| N03 | Add top-p, min-p and repetition penalty | Same | todo |
| N04 | Add maximum new tokens | Limit respected | todo |
| N05 | Add the Playground screen | Prompt a chosen checkpoint in the browser | todo |

## O. Live changes and safety nets

Needs: M

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| O01 | Label every setting Live, Restart, Surgery or New in code | A test fails if one is unlabelled | todo |
| O02 | Apply weight decay, clipping, dropout, label smoothing live | Each change logged at the right step | todo |
| O03 | Apply schedule, momentum, beta and per-layer rate changes live | Same | todo |
| O04 | Apply evaluation, checkpoint and logging intervals live | Same | todo |
| O05 | Apply data mix and curriculum changes live, validation unchanged | Mix changes; validation data identical | todo |
| O06 | Pause, rebuild and continue for batch size | Curve continues without a jump from reload | todo |
| O07 | Pause and switch optimizer | Change logged; state handling stated | todo |
| O08 | Pause and freeze or detach layers | Frozen weights stay identical | todo |
| O09 | Add label smoothing and token loss weights | Validation loss stays plain | todo |
| O10 | Add ignored tokens and auxiliary loss weights | Unit tests pass | todo |
| O11 | Add gradient noise, L1 penalty and max weight norm | Unit tests pass | todo |
| O12 | Add weight averaging (EMA) | Average matches a manual result | todo |
| O13 | Add auto-rollback to the last good checkpoint | Forced spike rolls back | todo |
| O14 | Add Muon for weight matrices, AdamW for the rest, iteration count setting | Overfit passes; benchmark recorded | todo |
| O15 | Add Lion | Overfit passes | todo |
| O16 | Add gradient checkpointing per layer | Same gradients, lower peak memory | todo |
| O17 | Add truncated backpropagation length (stateful models) | Test on a toy sequence passes | todo |

## P. Sweeps

Needs: M

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| P01 | Run a grid of values for one setting | Every value creates one run | todo |
| P02 | Add random search with a trial budget | Budget respected | todo |
| P03 | Add seeds per trial | Results grouped | todo |
| P04 | Add successive halving | Weak trials stop early | todo |
| P05 | Resume an interrupted sweep | No trial repeats | todo |

## Q. Builder screen (plan stage 8)

Needs: M

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| Q01 | Describe a model as a list of blocks in TOML | Current transformer is rebuilt from it | todo |
| Q02 | Check shapes before building | Mismatched config is rejected with the layer named | todo |
| Q03 | Calculate parameter count | Equals the built model's count | todo |
| Q04 | Calculate memory estimate | Compared with measured peak and error recorded | todo |
| Q05 | Show layers as blocks in the browser | Matches the config | todo |
| Q06 | Edit layer count, widths and order | Saved file builds | todo |
| Q07 | Pick a model family | Only families that exist are offered | todo |
| Q08 | Add residual and skip links | Bad links are rejected | todo |

## R. Model surgery

Needs: Q

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| R01 | Map old weights to new by name | Unchanged model copies exactly | todo |
| R02 | Add a layer and continue as a new branch | Parent run stays untouched | todo |
| R03 | Remove or reorder a layer | Matching weights copied, rest listed | todo |
| R04 | Widen hidden, feed-forward and projection sizes | Old part copied; loss jump recorded | todo |
| R05 | Change heads, key/value heads and head size | Same | todo |
| R06 | Change embedding size, tied embeddings and output head | Same | todo |
| R07 | Change context length | Same | todo |
| R08 | Toggle bias, QK normalisation and normalisation type | Same | todo |
| R09 | Show branches in Compare | Parent and branch point visible | todo |
| R10 | Switch an activation to or from GLU or SwiGLU | Extra weights created, old part copied, loss jump recorded | todo |

## S. Transformer options

Needs: Q

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| S01 | Add sinusoidal positions | Memorises one batch | todo |
| S02 | Add RoPE with base setting | Same, plus a reference check | todo |
| S03 | Add ALiBi | Same | todo |
| S04 | Add RMSNorm, BatchNorm and epsilon | Same | todo |
| S05 | Add pre or post normalisation | Same | todo |
| S06 | Add ReLU, GELU, SiLU and tanh | Same | todo |
| S07 | Add GLU and SwiGLU | Same; parameter count correct | todo |
| S08 | Add key/value head grouping | Matches full attention when counts are equal | todo |
| S09 | Add sliding-window attention | No attention outside the window | todo |
| S10 | Add bidirectional attention | Mask test passes | todo |
| S11 | Add cross-attention | Shape and gradient tests pass | todo |
| S12 | Add logit scale and clamp | Unit test passes | todo |
| S13 | Add drop path / layer drop | Off during validation | todo |
| S14 | Add MSE, contrastive and masked-token losses with their objectives | Each learns a toy task | todo |

## T. Mamba (plan stage 8)

Needs: Q

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| T01 | Write a plain Mamba step with state size, expansion and step-size rank | Matches a reference on tiny input | todo |
| T02 | Add the convolution width | Causality test passes | todo |
| T03 | Run a full sequence | Equals step-by-step result | todo |
| T04 | Memorise one batch | Loss below 0.05 | todo |
| T05 | Profile the loop | Hot spot written down | todo |
| T06 | Speed up the proven hot spot | Same outputs, faster | todo |
| T07 | Compare with the transformer at similar size, 3 seeds | Loss and time to target recorded | todo |

## U. Hybrid and custom blocks (plan stage 8)

Needs: T

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| U01 | Mix Mamba and attention layers in a set order | Memorises one batch | todo |
| U02 | Define the block interface: settings, forward, parameter count | Existing blocks use it | todo |
| U03 | Start Custom from blank or from a family copy | Both save as TOML | todo |
| U04 | Show a saved custom design in the family list | Selectable and builds | todo |
| U05 | Add one new Rust block as a worked example | Shape, gradient and memorise tests pass | todo |

## V. Other families

Needs: U

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| V01 | Add an MLP baseline | Memorises one batch | todo |
| V02 | Add a CNN baseline | Same | todo |
| V03 | Add an LSTM | Same | todo |
| V04 | Add a GRU | Same | todo |
| V05 | Add RWKV time and channel mixing | Same; step and sequence results agree | todo |

## W. Network views (plan stage 9)

Needs: Q

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| W01 | Capture gradient size per layer every N steps | Values match saved numbers | todo |
| W02 | Capture weight histograms | Same | todo |
| W03 | Capture activation heatmaps | Same | todo |
| W04 | Capture attention maps | Rows sum to 1 | todo |
| W05 | Flag dead neurons | Planted dead neuron is found | todo |
| W06 | Draw each view in the browser, one at a time | Values match | todo |
| W07 | Add refresh interval and an off switch | Speed with views off equals before | todo |
| W08 | Add profiler capture for a step range | Trace file produced | todo |

## X. Mixture of experts (plan stage 10)

Needs: Q, W

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| X01 | Add several expert layers in place of one feed-forward layer | Shape test passes | todo |
| X02 | Add a softmax router with temperature | Probabilities sum to 1 | todo |
| X03 | Pick top-k experts per token | Matches a hand-worked case | todo |
| X04 | Add shared experts | Always used | todo |
| X05 | Add load balancing and entropy loss | Usage evens out on a test | todo |
| X06 | Add router noise | Off during validation | todo |
| X07 | Add expert dropout and capacity limit | Unit tests pass | todo |
| X08 | Show expert usage and flag unused ones | Matches counts | todo |
| X09 | Add or widen experts by surgery | Old experts copied | todo |
| X10 | Compare with dense at similar compute per token, 3 seeds | Result recorded | todo |

## Y. Corpus screen and dataset creator

Needs: M

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| Y01 | Corpus screen: choose folders and weights | Creates the same shards as the command line | todo |
| Y02 | Corpus screen: preview samples, size and duplicates | Numbers match the data card | todo |
| Y03 | Import uploads with checks | Bad file rejected | todo |
| Y04 | Import Hugging Face downloads with licence recorded | Licence in data card | todo |
| Y05 | Add permitted web crawling | Blocked and disallowed pages are skipped | todo |
| Y06 | Support instruction, chat, and preferred/rejected formats | Bad rows rejected | todo |
| Y07 | Support media with captions | Pairs validated | todo |
| Y08 | Editor: view, edit, tag, approve, reject | Changes make a new version | todo |
| Y09 | Generate drafts with a permitted model, then review | Nothing enters unreviewed | todo |
| Y10 | Quality charts: length, duplicates, language mix, spot checks | Match a manual count | todo |
| Y11 | Export versioned JSONL and Parquet plus shards | Re-import matches | todo |

## Z. Performance

Needs: M (repeat whenever profiling shows a new hot spot)

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| Z01 | Profile the CPU path | Top costs listed | todo |
| Z02 | Profile the GPU path | Top costs listed | todo |
| Z03 | Read metrics from the GPU only every N steps | Speed gain measured | todo |
| Z04 | Compare basic, fused and flash attention if supported | Fastest recorded | todo |
| Z05 | Tune matrix block size and autotune | Gain measured | todo |
| Z06 | Tune prefetch, pinned memory and CPU threads | Gain measured | todo |
| Z07 | Write one custom CubeCL kernel for a proven hot spot | Same results, faster | todo |
| Z08 | Add WebGPU device as an option | Overfit test passes | todo |

## AA. Testing and evaluation

Needs: M, N

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| AA01 | Compare each layer and its gradients with PyTorch on tiny inputs | Within tolerance, run on every change | todo |
| AA02 | Add validation perplexity | Matches exp(loss) | todo |
| AA03 | Choose task benchmarks for promised skills | List in decisions.md | todo |
| AA04 | Run benchmarks at each checkpoint | Scores stored with the run | todo |
| AA05 | Add blind human review of fixed prompts | Rater cannot see model names | todo |
| AA06 | Test for copied training text and personal data | Planted case found | todo |
| AA07 | Test harmful outputs and needless refusals | Report produced | todo |
| AA08 | Run the final test set at release only | Each use is logged | todo |

## BB. Pre-training at full size

Needs: K, P, AA

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| BB01 | Train and freeze the tokenizer for the chosen corpus | Fingerprint recorded | todo |
| BB02 | Overfit one batch with the chosen model | Pass | todo |
| BB03 | Run small trials for size, rate and data mix | Choice recorded | todo |
| BB04 | Estimate hours and set the budget | Written before starting | todo |
| BB05 | Train with regular validation and checkpoints | Survives a session end | todo |
| BB06 | Check the pass rule | Beats baseline validation loss and writes coherent samples | todo |

## CC. Post-training

Needs: BB (fine-tuning tools can be tested on a small model first)

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| CC01 | Load a base checkpoint and never overwrite it | Original file unchanged | todo |
| CC02 | Import a permitted open model for fine-tuning | Outputs match the source on fixed inputs | todo |
| CC03 | Full supervised fine-tuning on instruction and chat data | Task score rises | todo |
| CC04 | Add LoRA: rank, alpha, targets, dropout | Base weights unchanged | todo |
| CC05 | Add adapters | Same | todo |
| CC06 | Add distillation with a permitted teacher | Loss and score recorded | todo |
| CC07 | Add DPO | Preferred answers score higher on held-out pairs | todo |
| CC08 | Add reward rules and rollouts | Rules unit-tested | todo |
| CC09 | Add PPO with KL penalty | Learns a toy reward | todo |
| CC10 | Add GRPO | Same | todo |
| CC11 | Safety training and refusal tests | Report before and after | todo |
| CC12 | Check the pass rule | Task scores up without a large drop elsewhere | todo |

## DD. Quantisation and pruning

Needs: AA

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| DD01 | Quantise to 8-bit | Score, speed and memory recorded | todo |
| DD02 | Quantise to 4-bit | Same | todo |
| DD03 | Add pruning amount and schedule | Same | todo |

## EE. Images, audio, video (plan stage 11)

Needs: S, Y

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| EE01 | Read and clean images | Broken files rejected | todo |
| EE02 | Add image patch encoder with image and patch size | Learns a tiny example | todo |
| EE03 | Fuse image and text by token concatenation | Caption toy task memorised | todo |
| EE04 | Fuse by cross-attention | Same | todo |
| EE05 | Add image augmentation: crop, flip, noise, masking | Off for validation | todo |
| EE06 | Read audio and make mel spectrograms | Values match a reference | todo |
| EE07 | Add audio encoder | Learns a tiny example | todo |
| EE08 | Read video and sample frames | Frame rate and count correct | todo |
| EE09 | Add video encoder | Learns a tiny example | todo |
| EE10 | Add diffusion objective | Learns a toy example | todo |

## FF. Product readiness

Needs: M (security before any non-localhost access)

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| FF01 | Interview likely users and name the one problem | Notes and decision recorded | todo |
| FF02 | Add logins | Unauthenticated requests are refused | todo |
| FF03 | Add per-user projects | One user cannot read another's runs | todo |
| FF04 | Check uploads (size, type, path) | Hostile test files rejected | todo |
| FF05 | Add backups and test a restore | Restored runs open | todo |
| FF06 | Add error reports and automatic restart | Killed server comes back | todo |
| FF07 | Data and model licence list, privacy note, delete a person's data | Deletion test passes | todo |
| FF08 | Versioned configs and upgrade tests | Old run opens in new version | todo |
| FF09 | Installer | Works on a clean machine | todo |
| FF10 | Documentation | A new person completes a training run from it | todo |

## GG. Scaling (path to massive scale)

Needs: all stages the product needs

| ID | Do | Passes when | Status |
| --- | --- | --- | --- |
| GG01 | Put the engine behind one interface: config in, events and checkpoints out | Studio tests pass through it | todo |
| GG02 | Data parallel on Kaggle's two T4s | Same result as one GPU within tolerance | todo |
| GG03 | Add local steps and sync interval | Recorded trade-off | todo |
| GG04 | Measure multi-GPU speedup | Near-linear or cause found | todo |
| GG05 | Benchmark against PyTorch distributed on rented machines | Cost per target score compared | todo |
| GG06 | Choose the scale engine | Entry in decisions.md | todo |
| GG07 | Shard data across machines | No duplicate or missing samples | todo |
| GG08 | Shard weights across machines | Matches single-machine outputs | todo |
| GG09 | Recover after a node fails | Forced failure resumes | todo |
| GG10 | Add job scheduling | Queued jobs run in order | todo |
| GG11 | Add cluster monitoring | Failures are visible | todo |
| GG12 | Add cost limits | Job stops at the limit | todo |

## Settings coverage

Every row of the plan's settings tables, and the stages that build it.

| Plan setting | Stages |
| --- | --- |
| Model family | Q07, V01, T01 |
| Number of layers | Q06, R02 |
| Hidden width, per layer | Q06, R04 |
| Feed-forward neurons, per layer | Q06, R04 |
| Bottleneck / projection size | R04 |
| Layer type and order, per layer | Q06, R03, U01 |
| Residual connections and scale | Q08, J10 |
| Vocabulary size | I02 |
| Embedding size | R06 |
| Context length | R07 |
| Position method and base | B06, S01, S02, S03 |
| Tied embeddings | R06 |
| Activation, per layer | S06, S07, R10 |
| Bias terms | R08 |
| Normalisation type and epsilon | S04, R08 |
| Normalisation position | S05 |
| Output head type and size | B10, R06 |
| Attention heads | B07, R05 |
| Key/value heads | S08, R05 |
| Head size | R05 |
| Attention type | B07, S10, S11, S09 |
| Window size | S09 |
| QK normalisation | R08 |
| Logit scale and clamp | S12 |
| Loss function | B11, S14, CC06 |
| Label smoothing | O09 |
| Class or token loss weights | O09 |
| Ignored tokens | O10 |
| Auxiliary loss weights | O10 |
| Gradient flow | O08 |
| Truncated backpropagation length | O17 |
| Gradient accumulation steps | J08 |
| Gradient checkpointing | O16 |
| Gradient clipping by norm or value | J07 |
| Gradient noise | O11 |
| Precision | E01, E02, E07 |
| Loss scaling | E03, E05 |
| Optimizer | B12, J03, O14, O15 |
| Learning rate, global and per layer | L08, O03 |
| Momentum, Nesterov | J03, O03 |
| Beta1, beta2, epsilon | J04, O03 |
| Weight decay and excluded layers | J04, O02 |
| Muon orthogonalisation iterations | O14 |
| Schedule | J05, J06 |
| Warmup steps, decay steps, minimum rate | J05 |
| Weight averaging (EMA) decay | O12 |
| Initialisation, per layer | J10 |
| Initial scale and residual scaling | J10 |
| Random seeds (weights, data, dropout) | F05 |
| Dropout: embedding, attention, feed-forward | J09, O02 |
| Drop path / layer drop | S13 |
| L1 penalty, max weight norm | O11 |
| Corpus folders and mix weights | H15, O05 |
| Train/validation split | H08 |
| Tokenizer type and special tokens | I01, I02, I03 |
| Sequence length and stride | H13 |
| Shuffle method and buffer size | H12 |
| Curriculum order | O05 |
| Deduplication and quality filter thresholds | H06, H07, H04 |
| Augmentation (crop, flip, noise, token masking) | EE05 |
| Image size and patch size | EE02 |
| Audio sample rate, window, mel bands | EE06 |
| Video frame rate and frame count | EE08 |
| Batch size | O06 |
| Maximum steps, epochs or tokens | J11 |
| Early stopping target and patience | J12 |
| Evaluation interval and batches | J02 |
| Checkpoint interval and number kept | G05 |
| Logging and visual refresh interval | O04, W07 |
| Device and backend | B01, C06, Z08 |
| CPU threads and data workers | Z06 |
| Multi-GPU method and sync interval | GG02, GG03 |
| Kernel fusion and compile options | C08 |
| MoE layers | X01 |
| Number of experts and shared experts | X01, X04 |
| Experts used per token (top-k) | X03 |
| Expert width | X09 |
| Router type and temperature | X02 |
| Router noise | X06 |
| Load balancing and router entropy loss | X05 |
| Expert dropout and capacity limit | X07 |
| Temperature, top-k, top-p, min-p | N02, N03 |
| Repetition penalty | N03 |
| Maximum new tokens | N04 |
| Fixed test prompts and metrics | M03 |
| Kernel fusion, autotune | C08, Z05 |
| Attention implementation | Z04 |
| Matrix multiply block size | Z05 |
| Prefetch batches, pinned memory | H16, Z06 |
| Length bucketing | J17 |
| GPU sync interval | Z03 |
| Profiler capture | W08 |
| Base checkpoint | CC01 |
| Method | CC03, CC04, CC05 |
| LoRA rank, alpha, target layers, dropout | CC04 |
| Distillation teacher, temperature, weight | CC06 |
| RL method | CC07, CC09, CC10 |
| Reward rules, KL penalty, rollout count | CC08, CC09 |
| Quantisation | DD01, DD02 |
| Pruning amount and schedule | DD03 |
| Image, audio and video encoder size | EE02, EE07, EE09 |
| Modality fusion method | EE03, S11 |
| Training objective | B11, S14, EE10 |
| Sweep method and trial budget | P01, P02, P04 |
| Seeds per trial | P03 |
| Stop on invalid numbers or loss spike | J13 |
| Auto-rollback to last good checkpoint | O13 |
| GPU time budget | J16 |
