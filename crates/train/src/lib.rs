//! OSRI `train` crate: the training loop. It must work without the interface.

use burn::nn::loss::CrossEntropyLossConfig;
use burn::optim::{AdamWConfig, GradientsParams, ModuleOptimizer};
use burn::tensor::{Device, Int, Tensor, TensorData};
use data::Batch;
use model::transformer::{Transformer, TransformerConfig};

/// Name of this crate, used by the first smoke test.
pub fn name() -> &'static str {
    "train"
}

/// Turn a byte [`Batch`] into two integer tensors of shape `[batch, seq]`: inputs and targets.
pub fn batch_to_tensors(batch: &Batch, device: &Device) -> (Tensor<2, Int>, Tensor<2, Int>) {
    let shape = [batch.batch_size, batch.seq_len];
    let to_tensor = |bytes: &[u8]| {
        let ids: Vec<i64> = bytes.iter().map(|b| i64::from(*b)).collect();
        Tensor::<2, Int>::from_data(TensorData::new(ids, shape), device)
    };
    (to_tensor(&batch.inputs), to_tensor(&batch.targets))
}

/// Mean cross-entropy between `logits` `[batch, seq, vocab]` and the target ids `[batch, seq]`.
/// Returns a one-element tensor. Stage B11.
pub fn next_byte_loss(logits: Tensor<3>, targets: Tensor<2, Int>) -> Tensor<1> {
    let [batch, seq, vocab] = logits.dims();
    let device = logits.device();
    let loss = CrossEntropyLossConfig::new().init(&device);
    loss.forward(
        logits.reshape([batch * seq, vocab]),
        targets.reshape([batch * seq]),
    )
}

/// One training step: forward, loss, backward, optimizer update. Returns the updated model and
/// the loss measured before the update. Stage B12.
///
/// Reading the loss as a number waits for the device. That is fine on the CPU; later stages read
/// it only every N steps (speed rule 3 in the plan).
pub fn train_step(
    model: Transformer,
    optimizer: &mut ModuleOptimizer,
    inputs: Tensor<2, Int>,
    targets: Tensor<2, Int>,
    learning_rate: f64,
) -> (Transformer, f32) {
    let loss = next_byte_loss(model.forward(inputs), targets);
    let value = loss.clone().into_scalar::<f32>();
    let grads = GradientsParams::from_grads(loss.backward(), &model);
    (optimizer.step(learning_rate, model, grads), value)
}

/// Settings for training on one fixed batch (the stage 1 overfit test).
#[derive(Debug, Clone)]
pub struct FixedBatchSettings {
    pub steps: usize,
    pub batch_size: usize,
    pub seq_len: usize,
    pub seed: u64,
    pub learning_rate: f64,
}

impl Default for FixedBatchSettings {
    fn default() -> Self {
        Self {
            steps: 300,
            batch_size: 4,
            seq_len: 32,
            seed: 0,
            learning_rate: 1e-3,
        }
    }
}

/// Train the tiny transformer on one fixed batch cut from `text`, calling `report(step, loss)`
/// after every step (steps count from 1). Returns every loss. Stage B13.
pub fn train_on_fixed_batch(
    text: &[u8],
    settings: &FixedBatchSettings,
    mut report: impl FnMut(usize, f32),
) -> Result<Vec<f32>, String> {
    let config = TransformerConfig::tiny();
    if settings.seq_len > config.max_len {
        return Err(format!(
            "seq_len {} is longer than the model's max_len {}",
            settings.seq_len, config.max_len
        ));
    }
    let batch = data::fixed_batch(text, settings.batch_size, settings.seq_len, settings.seed)
        .ok_or("the text is too short for one batch of this size")?;
    let device = model::cpu_device().autodiff();
    device.seed(settings.seed);
    let mut net = config.init(&device);
    let mut optimizer = AdamWConfig::new().init();
    let (inputs, targets) = batch_to_tensors(&batch, &device);

    let mut losses = Vec::with_capacity(settings.steps);
    for step in 1..=settings.steps {
        let (updated, loss) = train_step(
            net,
            &mut optimizer,
            inputs.clone(),
            targets.clone(),
            settings.learning_rate,
        );
        net = updated;
        report(step, loss);
        losses.push(loss);
    }
    Ok(losses)
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::transformer::TransformerConfig;

    const TEXT: &[u8] =
        b"It was the best of times, it was the worst of times, it was the age of wisdom.";

    #[test]
    fn reports_its_name() {
        assert_eq!(name(), "train");
    }

    #[test]
    fn batch_converts_to_integer_tensors() {
        let device = model::cpu_device();
        let batch = data::fixed_batch(TEXT, 3, 8, 1).unwrap();
        let (inputs, targets) = batch_to_tensors(&batch, &device);
        assert_eq!(inputs.dims(), [3, 8]);
        assert_eq!(targets.dims(), [3, 8]);
        let ids = inputs.into_data().try_into_vec_as::<i64>().unwrap();
        assert_eq!(ids[0], i64::from(batch.inputs[0]));
    }

    #[test]
    fn equal_scores_give_exactly_ln_vocab() {
        // With every score equal the model is guessing among 256 bytes: loss = ln(256).
        let device = model::cpu_device();
        let logits = Tensor::<3>::zeros([2, 5, 256], &device);
        let targets = Tensor::<2, Int>::from_ints([[1, 2, 3, 4, 5], [6, 7, 8, 9, 10]], &device);
        let loss = next_byte_loss(logits, targets).into_scalar::<f32>();
        assert!((loss - 256f32.ln()).abs() < 1e-4, "loss was {loss}");
    }

    #[test]
    fn untrained_model_loss_is_near_ln_256() {
        let device = model::cpu_device();
        device.seed(0);
        let net = TransformerConfig::tiny().init(&device);
        let batch = data::fixed_batch(TEXT, 4, 32, 3).unwrap();
        let (inputs, targets) = batch_to_tensors(&batch, &device);
        let loss = next_byte_loss(net.forward(inputs), targets).into_scalar::<f32>();
        // ln(256) = 5.545. A fresh model is slightly worse than guessing evenly.
        assert!((loss - 5.545).abs() < 0.6, "untrained loss was {loss}");
    }

    #[test]
    fn one_adamw_step_lowers_the_loss_on_the_same_batch() {
        let device = model::cpu_device().autodiff();
        device.seed(0);
        let net = TransformerConfig::tiny().init(&device);
        let mut optimizer = AdamWConfig::new().init();
        let batch = data::fixed_batch(TEXT, 4, 32, 3).unwrap();
        let (inputs, targets) = batch_to_tensors(&batch, &device);

        let (net, before) = train_step(net, &mut optimizer, inputs.clone(), targets.clone(), 3e-3);
        let after = next_byte_loss(net.forward(inputs), targets).into_scalar::<f32>();
        assert!(before.is_finite() && after.is_finite());
        assert!(after < before, "loss went from {before} to {after}");
    }

    #[test]
    fn fixed_batch_loop_runs_the_requested_number_of_steps() {
        let settings = FixedBatchSettings {
            steps: 4,
            ..FixedBatchSettings::default()
        };
        let mut seen = Vec::new();
        let losses =
            train_on_fixed_batch(TEXT, &settings, |step, loss| seen.push((step, loss))).unwrap();
        assert_eq!(losses.len(), 4);
        assert_eq!(
            seen.iter().map(|(s, _)| *s).collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );
        assert!(losses.iter().all(|l| l.is_finite()));
    }

    #[test]
    fn too_long_sequence_or_short_text_is_an_error() {
        let long = FixedBatchSettings {
            seq_len: 1000,
            ..FixedBatchSettings::default()
        };
        assert!(train_on_fixed_batch(TEXT, &long, |_, _| {}).is_err());
        assert!(train_on_fixed_batch(b"hi", &FixedBatchSettings::default(), |_, _| {}).is_err());
    }

    /// Stage B14, the plan's stage 1 pass test. Debug builds of Burn are far too slow for this, so
    /// it only runs on request: `cargo test --release -p train -- --ignored`
    /// (or `tools/check.sh --slow`).
    #[test]
    #[ignore = "slow in debug builds; run with --release -- --ignored"]
    fn overfit_one_fixed_batch_reaches_loss_below_0_05() {
        let text = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../samples/tiny.txt"
        ))
        .unwrap();
        let settings = FixedBatchSettings {
            steps: 150,
            ..FixedBatchSettings::default()
        };
        let losses = train_on_fixed_batch(&text, &settings, |_, _| {}).unwrap();
        assert!(losses[0] > 5.0, "first loss {}", losses[0]);
        let last = *losses.last().unwrap();
        assert!(last < 0.05, "final loss {last}");
    }
}
