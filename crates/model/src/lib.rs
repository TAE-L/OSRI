//! OSRI `model` crate: turns a config into a network.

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
}
