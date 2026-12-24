<!-- Working copy of the plan. Created: 2026-12-21 21:53 IST. Last updated: 2026-12-24 09:12 IST
Started identical to OSRI-full-plan.md (kept as plan_original.md). Changed on 2026-12-23 11:04 IST by D-002 and D-003, and on 2026-12-24 09:12 IST by D-009. Change it only after a decision is recorded in decisions.md. -->

# OSRI: Openweight System for Research and Innovation

Draft plan · December 21, 2026 · Revised 2026-12-24 09:12 IST (decisions D-002, D-003, D-009; original in plan_original.md)

## Goal

One app where you pick data, set up a model, train it, watch it learn and compare runs to find what actually made it better or faster.

OSRI is for anyone to test, research, make or use AI, whatever their hardware or background. It also teaches in depth how each part works and why runs break.

The research target is to reach the same validation score with 10x less compute than a fixed baseline. The studio is the measuring tool for that.

This is a product, not only a learning project. We prove every part at small scale, then run the same design at massive scale.

## Tech choices

| Part | Choice | Speed reason |
| --- | --- | --- |
| Language | Rust, one Cargo workspace | Native code, safe multithreading |
| Framework | [Burn](https://lib.rs/crates/burn-remote) 0.22 with kernel fusion | Merges operations to cut memory traffic |
| GPU | Burn CUDA backend; custom CubeCL kernels for proven hot spots | Tune only what profiling shows is slow |
| GPU challenger | tch-rs (libtorch), benchmarked against Burn | Mature PyTorch kernels may be faster |
| CPU | SIMD backend, target-cpu=native | Uses everything the i3 has |
| Build | Release mode, LTO, one codegen unit; sccache for development | Faster program, quicker rebuilds |
| Data | Pre-tokenised memory-mapped shards, background prefetch | The GPU doesn’t wait for data |
| Metrics | Binary messages on a separate thread | Logging doesn’t block training |
| Server and interface | axum, WebSockets, uPlot | Very low overhead |
| Records | SQLite for runs, binary files for tensors, safetensors for weights | Fast writes and loads |
| Profiling | perf or flamegraph, Nsight Systems, criterion | Find the real bottleneck |

In Rust you will write some things that Python libraries give free, such as parts of MoE, some optimizers (Muon, if missing) and several visuals. The i3 will also compile slowly, so keep the crates small and separate. Stage 1 should prove that training runs on both your laptop and Kaggle.

### Speed rules

1. Benchmark Burn against tch-rs on the same small model in stage 1, then keep the winner.
2. Kaggle’s T4 is an older GPU: use 16-bit (fp16) precision, and don’t count on bf16 or the newest attention kernels.
3. Read metrics back from the GPU only every N steps, because each read stalls it.
4. Group similar sequence lengths to avoid wasted padding.
5. Turn heavy visuals off during speed runs.
6. Track tokens per second and time to target loss for every change.

## Architecture

Five pieces, kept separate:

1. **Corpus manager** turns folders of files into training shards.
2. **Model builder** turns a config into a network.
3. **Trainer** runs the loop and emits events.
4. **Recorder** saves metrics, checkpoints and configs.
5. **Interface** reads from the recorder and sends commands to the trainer.

The trainer must work from the command line without the interface. That way the same code runs on Kaggle.

## Model architectures

On the Builder screen you pick a family, then edit it layer by layer.

| Family | What it is | Extra settings | Build when |
| --- | --- | --- | --- |
| Transformer | Attention plus feed-forward layers | See Attention settings | First |
| Mamba | State-space layers that carry a running state | State size, convolution width, expansion, step-size rank | After the transformer works |
| Hybrid | Mamba and attention layers mixed | Order of layers | After Mamba |
| RWKV | Recurrent design that trains in parallel | Time and channel mixing sizes | Later |
| RNN (LSTM, GRU) | Step-by-step memory | State size | Later |
| MLP, CNN | Simple baselines | Layer and filter sizes | Later |
| Custom | Your own design | Whatever your block declares | After two families work |

**Making your own architecture**

1. Choose **Custom** and start from a blank stack or a copy of any family.
2. Add blocks: embedding, attention, Mamba, convolution, feed-forward, MoE, normalisation, output.
3. Connect them in order and add residual or skip links. The studio rejects shapes that don’t match.
4. Save it as a TOML file. It then appears in the family list.
5. For a new kind of block, write one Rust module that declares its settings, its forward step and its parameter count. Autodiff handles gradients for supported operations.
6. Test it: shapes pass, gradients are finite, and it memorises one batch.

Compare families at similar parameter count and on identical data. Also report time to target, because a faster design per step may need more steps. A plain Mamba loop can be slow, so profile it before judging it.

## Settings you can change

Change column: **Live** = next step · **Restart** = checkpoint and rebuild the loop · **Surgery** = copy weights into a new model · **New** = needs a new run.

### Model structure

| Setting | Options | Change |
| --- | --- | --- |
| Model family | transformer, Mamba, hybrid, RWKV, RNN (LSTM, GRU), MLP, CNN, custom | New |
| Number of layers | any | Surgery |
| Hidden width, per layer | any | Surgery |
| Feed-forward neurons, per layer | any | Surgery |
| Bottleneck / projection size | any | Surgery |
| Layer type and order, per layer | attention, feed-forward, MoE, conv | Surgery |
| Residual connections and scale | on/off, value | Surgery |
| Vocabulary size | any | New |
| Embedding size | any | Surgery |
| Context length | any | Surgery |
| Position method and base | learned, sinusoidal, RoPE, ALiBi | New |
| Tied embeddings | on/off | Surgery |
| Activation, per layer | ReLU, GELU, SiLU, tanh, GLU, SwiGLU | Restart; Surgery when switching to or from GLU or SwiGLU, because they change the weight shapes |
| Bias terms | on/off, per layer | Surgery |
| Normalisation type and epsilon | LayerNorm, RMSNorm, BatchNorm | Surgery |
| Normalisation position | pre, post | Restart |
| Output head type and size | any | Surgery |

### Attention

| Setting | Options | Change |
| --- | --- | --- |
| Attention heads | any that divides width | Surgery |
| Key/value heads | any | Surgery |
| Head size | any | Surgery |
| Attention type | causal, bidirectional, cross, sliding window | New |
| Window size | any | Restart |
| QK normalisation | on/off | Surgery |
| Logit scale and clamp | value | Restart |

### Forward and backward pass

| Setting | Options | Change |
| --- | --- | --- |
| Loss function | cross-entropy, MSE, contrastive, distillation | Restart |
| Label smoothing | 0 to 1 | Live |
| Class or token loss weights | values | Live |
| Ignored tokens | list | Restart |
| Auxiliary loss weights | values | Live |
| Gradient flow | autodiff, detach or freeze per layer | Restart |
| Truncated backpropagation length | steps | Restart |
| Gradient accumulation steps | any | Live |
| Gradient checkpointing | on/off, per layer | Restart |
| Gradient clipping by norm or value | threshold | Live |
| Gradient noise | amount | Live |
| Precision | 32-bit, 16-bit, bf16 | Restart |
| Loss scaling | value, automatic | Live |

Training may use label smoothing, loss weights or other extra terms, but validation always uses plain cross-entropy, so runs stay comparable.

### Optimizer and schedule

| Setting | Options | Change |
| --- | --- | --- |
| Optimizer | SGD, AdamW, Muon, Lion | Restart |
| Learning rate, global and per layer | value | Live |
| Momentum, Nesterov | value, on/off | Live |
| Beta1, beta2, epsilon | values | Live |
| Weight decay and excluded layers | value, list | Live |
| Muon orthogonalisation iterations | count | Live |
| Schedule | constant, linear, cosine, step, one-cycle | Live |
| Warmup steps, decay steps, minimum rate | values | Live |
| Weight averaging (EMA) decay | value | Live |

### Initialisation and regularisation

| Setting | Options | Change |
| --- | --- | --- |
| Initialisation, per layer | normal, uniform, Xavier, Kaiming, orthogonal | New |
| Initial scale and residual scaling | values | New |
| Random seeds (weights, data, dropout) | numbers | New |
| Dropout: embedding, attention, feed-forward | 0 to 1 | Live |
| Drop path / layer drop | 0 to 1 | Live |
| L1 penalty, max weight norm | values | Live |

### Data

| Setting | Options | Change |
| --- | --- | --- |
| Corpus folders and mix weights | list | Live |
| Train/validation split | ratio | New |
| Tokenizer type and special tokens | byte, BPE, list | New |
| Sequence length and stride | tokens | Restart |
| Shuffle method and buffer size | values | Restart |
| Curriculum order | rule | Live |
| Deduplication and quality filter thresholds | values | New |
| Augmentation (crop, flip, noise, token masking) | on/off, strength | Live |
| Image size and patch size | pixels | New |
| Audio sample rate, window, mel bands | values | New |
| Video frame rate and frame count | values | New |

### Loop, hardware and records

| Setting | Options | Change |
| --- | --- | --- |
| Batch size | any | Restart |
| Maximum steps, epochs or tokens | values | Live |
| Early stopping target and patience | values | Live |
| Evaluation interval and batches | values | Live |
| Checkpoint interval and number kept | values | Live |
| Logging and visual refresh interval | steps | Live |
| Device and backend | CPU, CUDA, WebGPU | Restart |
| CPU threads and data workers | counts | Restart |
| Multi-GPU method and sync interval | data parallel, local steps | Restart |
| Kernel fusion and compile options | on/off | Restart |

### Mixture of experts

| Setting | Options | Change |
| --- | --- | --- |
| MoE layers | list | Surgery |
| Number of experts and shared experts | counts | Surgery |
| Experts used per token (top-k) | count | Restart |
| Expert width | neurons | Surgery |
| Router type and temperature | softmax, noisy; value | Restart |
| Router noise | amount | Live |
| Load balancing and router entropy loss | weights | Live |
| Expert dropout and capacity limit | values | Restart |

### Generation and testing

| Setting | Options | Change |
| --- | --- | --- |
| Temperature, top-k, top-p, min-p | values | Live |
| Repetition penalty | value | Live |
| Maximum new tokens | count | Live |
| Fixed test prompts and metrics | list | New |

### Performance

| Setting | Options | Change |
| --- | --- | --- |
| Kernel fusion, autotune | on/off | Restart |
| Attention implementation | basic, fused, flash (if supported) | Restart |
| Matrix multiply block size | values | Restart |
| Prefetch batches, pinned memory | count, on/off | Restart |
| Length bucketing | on/off, bucket sizes | Restart |
| GPU sync interval | steps | Live |
| Profiler capture | step range | Live |

### Fine-tuning, distillation and RL

| Setting | Options | Change |
| --- | --- | --- |
| Base checkpoint | file | New |
| Method | full, LoRA, adapters | New |
| LoRA rank, alpha, target layers, dropout | values | Restart |
| Distillation teacher, temperature, weight | permitted open model, values | Restart |
| RL method | DPO, PPO, GRPO | New |
| Reward rules, KL penalty, rollout count | values | Restart |

### Efficiency and media

| Setting | Options | Change |
| --- | --- | --- |
| Quantisation | none, 8-bit, 4-bit | Restart |
| Pruning amount and schedule | values | Live |
| Image, audio and video encoder size | layers, width | Surgery |
| Modality fusion method | token concat, cross-attention | New |
| Training objective | next token, masked, diffusion, contrastive | New |

### Experiments and safety nets

| Setting | Options | Change |
| --- | --- | --- |
| Sweep method and trial budget | grid, random, successive halving | New |
| Seeds per trial | count | New |
| Stop on invalid numbers or loss spike | on/off, threshold | Live |
| Auto-rollback to last good checkpoint | on/off | Live |
| GPU time budget | hours | Live |

This list covers the settings planned here; new methods add new ones. So the config must accept new fields without breaking old runs.

## Live changes

Not everything can change mid-run.

| Kind | Examples | How it works |
| --- | --- | --- |
| Live | Learning rate, weight decay, clipping, dropout, data mix | Applied at the next step |
| Pause and resume | Batch size, optimizer, frozen layers | Checkpoint, rebuild the loop, continue |
| Model surgery | Add a layer, widen a layer, add an expert | Build the new model, copy matching weights, continue as a new branch |

Every change is logged with its step number. Otherwise you can’t explain the curve later.

## Screens

1. **Corpus:** choose folders, preview samples, see size and duplicates.
2. **Builder:** set layers as blocks, with live parameter count and memory estimate.
3. **Training:** loss, learning rate, speed, time left and sample outputs.
4. **Inside the network:** gradient size per layer, weight histograms, activation heatmaps, attention maps, dead neurons and expert usage.
5. **Compare:** two or more runs side by side.
6. **Playground:** prompt a checkpoint.

Refresh the heavy visuals every few hundred steps. Drawing every neuron at every step would slow training badly.

## Teaching layer

Every setting and every warning comes with a plain-language explanation: what it does, what goes wrong if it is too high or too low, and how to see its effect in the app. When a run breaks, the app shows the chain of events behind it: warnings, setting changes with their step numbers, and checkpoints. Each model family and each network view gets a short "how it works" page. A new setting or warning is not finished until its explanation exists.

## Corpus selector

- Pick one or many folders, each with a weight.
- Detect file types: text and code first, then images, audio and video.
- Clean: remove duplicates, broken files and junk text.
- Split into train and validation, then lock the validation set.
- Fingerprint every dataset version, so comparisons use identical data.
- Save the source and licence of each corpus.

Later media types each need their own encoder: image patches, audio spectrograms and sampled video frames. They also need captions or labels if the model is to link them with text.

## Mixture of experts

- Replace some feed-forward layers with several expert layers and a router.
- Settings: number of experts, experts used per token, expert width, which layers, load balancing strength.
- Show how often each expert is chosen and flag unused ones.

MoE saves compute per parameter because only some experts run. It doesn’t automatically save memory, and it may not help at very small sizes. Test it against a dense model with similar compute per token.

## Comparing runs

Each run records:

- Validation loss on the locked set (plain cross-entropy, whatever the training loss uses)
- Loss per byte as well as per token, because loss per token cannot be compared between tokenizers
- Outputs for fixed test prompts
- Wall time, tokens per second and tokens seen
- Peak memory, estimated operations (FLOPs) and device used
- Full config, code version and data fingerprint

The compare screen shows:

- What settings differ
- Loss against steps, tokens, time and FLOPs (use loss per byte when tokenizers differ)
- Compute needed to reach your target score (the 10x number)

**Why it improved** can only be answered with controlled tests. If two runs differ in one setting, the studio can credit that setting. If they differ in several, it should say the cause is unknown. Run at least 3 seeds before trusting a small gain.

## Datasets

Every dataset moves through the same steps, and each step saves a new version.

1. **Import:** record the source, licence and date. Reject data we have no right to use.
2. **Clean:** fix encoding, remove broken files and filter junk.
3. **Protect:** strip personal data and secrets.
4. **Deduplicate:** remove exact and near copies.
5. **Split:** train, validation and a locked test set, before any tuning.
6. **Check:** search train for test examples and remove them.
7. **Shard:** tokenise, fingerprint and write a short data card.

## Dataset creator

A screen for building our own datasets.

- **Sources:** folders, uploads, permitted web crawls and Hugging Face downloads.
- **Formats:** plain text, instruction and answer, chat, preferred and rejected pairs, media with captions.
- **Editor:** view, edit, tag, approve and reject examples.
- **Generate:** draft examples with a model whose licence allows it, then review them.
- **Quality:** length charts, duplicate rate, language mix, automatic filters and random spot checks.
- **Export:** versioned JSONL or Parquet, plus training shards.

## Pre-training

Teaches general knowledge from large raw text.

1. Train the tokenizer on a sample of the training split, then freeze it.
2. Overfit one batch.
3. Run small trials to choose size, learning rate and data mix.
4. Train at full size with regular validation and checkpoints.
5. Pass: beats the baseline on validation loss and writes coherent samples.

## Post-training

Teaches the model to be useful. Keep the pre-trained checkpoint unchanged.

1. Supervised fine-tuning on instruction and chat data.
2. Preference training (DPO) if answers need ranking.
3. RL with reward rules only after the first two work.
4. Safety training and refusal tests.
5. Pass: scores higher on task tests without a large drop elsewhere.

## Testing

| Test | What it checks | When |
| --- | --- | --- |
| Code tests | Layers and gradients match PyTorch on tiny inputs | Every code change |
| Smoke run | One batch can be memorised | Before long runs |
| Validation | Loss and perplexity | During training |
| Task benchmarks | Skills the product promises | Each checkpoint |
| Human review | Fixed prompts, rated without knowing the model | Each release |
| Memorisation | Copied training text or personal data | Each release |
| Safety | Harmful outputs and needless refusals | Each release |
| Final test set | Performance on unseen data | Release only |

Each checkpoint also saves optimizer state, random state and data position, so resumed runs continue correctly.

## The 10x rule

- Fix the baseline, target validation loss, data and hardware.
- Measure GPU hours to reach the target, including failed restarts of that run.
- 10x means one tenth of the baseline’s GPU hours, confirmed over 3 seeds.
- Screen ideas with short runs; give the 3 full seeds only to promising ones.
- Estimate hours before each run and keep a weekly compute budget.

## Also needed

- Tokenizer trainer and viewer
- Automatic checkpoints and resume, because Kaggle sessions end
- A check that the model can memorise one batch before a long run
- Warnings for loss spikes, invalid numbers and out-of-memory risk
- Export of a run folder, to move it between your laptop and Kaggle
- Sweeps that try a list of values automatically
- Fine-tuning from an open model

## Path to massive scale

Keep the trainer behind one interface: config in, events and checkpoints out. The studio then survives a change of engine.

Rust stays for the data tools, server, records and first engine. Before scaling up, benchmark it against PyTorch with its distributed tools on rented multi-GPU machines. Use whichever wins on cost per target score and survives failures. This avoids betting the product on one framework.

| Step | Scale | Must work before moving on |
| --- | --- | --- |
| A | One GPU | Stages 1 to 7 |
| B | Several GPUs, one machine | Data parallel training, near-linear speedup |
| C | Several machines | Sharded data and weights, resume after a node fails |
| D | Large cluster | Job scheduling, monitoring, cost limits |

## Product requirements

- **Users:** interview a few likely users early and name the one problem we solve better than existing tools.
- **Security:** logins, per-user projects, no exposed training server, checked uploads.
- **Reliability:** backups, error reports, automatic restart.
- **Legal:** data and model licences, privacy, a way to delete a person’s data.
- **Release:** installer, documentation, versioned configs and upgrade tests.

## Build order

Do the steps in order. Don’t start a stage until the previous test passes.

### Setup (once)

1. Install Rust with rustup, and install Git.
2. Create a Cargo workspace with five crates: `data`, `model`, `train`, `record`, `server`. Add a `cli` program.
3. Pin the Burn version in the workspace file and commit the lock file.
4. Make folders named `configs`, `corpora` and `runs`.

The command you’re building toward is `cargo run --release -p cli -- train configs/tiny.toml`.

### What to do at each stage

| Stage | Do this | Passes when |
| --- | --- | --- |
| 1. Tiny trainer | Write a transformer of about 1M parameters that reads one text file byte by byte. Train on one fixed batch. Run it on the i3 and on Kaggle. Benchmark Burn against tch-rs. | Loss on that batch falls below 0.05 |
| 2. Recording | Load all settings from TOML. Save config, loss, time and checkpoint in `runs/<id>`. | Two runs with one seed give nearly the same curve, within a tolerance written down in this stage (GPU runs may not match bit for bit) |
| 3. Resume on Kaggle | Stop a run midway, export it and continue it. | Its curve matches an unbroken run closely |
| 4. Data | Read two folders, clean, split, tokenise into shards and fingerprint them. | Samples match the chosen mix within 2 points |
| 5. Baseline | Train on TinyStories. Repeat with 3 seeds. | You have a target loss and the time to reach it |
| 6. Dashboard | Stream loss and speed to the browser. Add pause, resume and learning rate control. | A rate change appears in the log at the right step |
| 7. Compare | Show setting differences, curves and time to target. | Two runs compare correctly on the same data |
| 8. Architectures | Add the Builder screen, then Mamba, then custom blocks. | Each memorises one batch |
| 9. Network views | Add gradient, weight and activation views. | Values match the saved numbers |
| 10. MoE | Add the router and experts. | All experts are used; compared against dense |
| 11. Media | Add images, then audio, then video. | Each learns a tiny example |

### When a stage fails

1. Go back to the last version that passed.
2. Shrink the problem: one batch, one layer, fixed seed.
3. Check shapes, then input and target alignment, then gradients, then learning rate.
4. Change one thing and record the result.

### Your 10x experiments (start after stage 7)

1. Write down your idea and what you expect.
2. Change one setting from the baseline.
3. Run 3 seeds with the same data and hardware.
4. Keep it only if it beats the baseline by more than the seed-to-seed spread.
5. Make the winner the new baseline, and keep the original for measuring total speedup.

## First version

Stages 1 to 7 are the first real product: a text-only studio that shows whether a change helped and what it cost.
