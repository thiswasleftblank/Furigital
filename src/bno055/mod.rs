// Copyright 2026 thiswasleftblank
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://apache.org
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

mod driver;
mod hal;
pub mod registers;

pub use hal::{Bno055, Calibration, ImuData, Quaternion, Vector3};

#[derive(Debug)]
pub enum ImuError {
    I2c(rppal::i2c::Error),
    InvalidChipId(u8),
}

impl std::fmt::Display for ImuError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::I2c(error) => write!(f, "I2C error: {error}"),
            Self::InvalidChipId(id) => write!(f, "Invalid BNO055 chip ID: 0x{id:02X}"),
        }
    }
}

impl std::error::Error for ImuError {}

impl From<rppal::i2c::Error> for ImuError {
    fn from(error: rppal::i2c::Error) -> Self {
        Self::I2c(error)
    }
}
