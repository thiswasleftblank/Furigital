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
