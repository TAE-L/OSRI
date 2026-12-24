//! OSRI `model` crate: turns a config into a network.

pub mod attention;
pub mod block;
pub mod embed;
pub mod feed_forward;
pub mod transformer;

use burn::tensor::{Device, Tensor};

/// Name of this crate, used by the first smoke test.
pub fn name() -> &'static str {
    "model"
}

/// The CPU device used by default (Burn's pure-Rust `flex` backend). Stage B01.
pub fn cpu_device() -> Device {
    Device::flex()
}

/// Multiply a 2x3 matrix by a 3x2 matrix on `device`; returns the 2x2 result row by row.
pub fn matmul_demo(device: &Device) -> Vec<f32> {
    let a = Tensor::<2>::from_floats([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]], device);
    let b = Tensor::<2>::from_floats([[7.0, 8.0], [9.0, 10.0], [11.0, 12.0]], device);
    a.matmul(b)
        .into_data()
        .try_into_vec::<f32>()
        .expect("result is f32")
}

/// Gradient of `sum(x * x)` with respect to `x`, taken with autodiff on the CPU device. Stage B02.
/// The exact answer is `2 * x`.
pub fn square_sum_gradient(values: [f32; 3]) -> Vec<f32> {
    let device = cpu_device().autodiff();
    let x = Tensor::<1>::from_floats(values, &device).require_grad();
    let loss = (x.clone() * x.clone()).sum();
    let grads = loss.backward();
    x.grad(&grads)
        .expect("x was marked require_grad")
        .into_data()
        .try_into_vec::<f32>()
        .expect("gradient is f32")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_its_name() {
        assert_eq!(name(), "model");
    }

    #[test]
    fn matmul_matches_hand_calculation() {
        // Hand-checked: row 1 = [1*7+2*9+3*11, 1*8+2*10+3*12] = [58, 64]
        //               row 2 = [4*7+5*9+6*11, 4*8+5*10+6*12] = [139, 154]
        assert_eq!(matmul_demo(&cpu_device()), vec![58.0, 64.0, 139.0, 154.0]);
    }

    #[test]
    fn gradient_matches_hand_calculation() {
        // d/dx sum(x*x) = 2x, so [1, 2, 3] gives [2, 4, 6].
        assert_eq!(square_sum_gradient([1.0, 2.0, 3.0]), vec![2.0, 4.0, 6.0]);
        assert_eq!(square_sum_gradient([-1.5, 0.0, 4.0]), vec![-3.0, 0.0, 8.0]);
    }
}
