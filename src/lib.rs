#![cfg_attr(not(feature = "use_std"), no_std)]
pub mod mpu6050;
mod register;

#[cfg(test)]
mod tests {
    use super::*;
}
