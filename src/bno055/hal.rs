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

use super::driver::Bno055Driver;
use super::registers::DATA_LENGTH;
use super::ImuError;

#[derive(Clone, Copy, Debug, Default)]
pub struct Quaternion {
    pub w: f32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Calibration {
    pub system: u8,
    pub gyroscope: u8,
    pub accelerometer: u8,
    pub magnetometer: u8,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ImuData {
    pub orientation: Quaternion,
    pub angular_velocity: Vector3,
    pub acceleration: Vector3,
    pub linear_acceleration: Vector3,
    pub calibration: Calibration,
}

pub struct Bno055 {
    driver: Bno055Driver,
}

impl Bno055 {
    pub fn init() -> Result<Self, ImuError> {
        let mut driver = Bno055Driver::new()?;
        driver.configure()?;

        Ok(Self { driver })
    }

    pub fn read(&mut self) -> Result<ImuData, ImuError> {
        let raw = self.driver.read_data()?;
        let calibration = self.driver.read_calibration()?;

        let acceleration = Vector3 {
            x: read_i16(&raw, 0) as f32 / 100.0,
            y: read_i16(&raw, 2) as f32 / 100.0,
            z: read_i16(&raw, 4) as f32 / 100.0,
        };

        let angular_velocity = Vector3 {
            x: read_i16(&raw, 12) as f32 / 16.0,
            y: read_i16(&raw, 14) as f32 / 16.0,
            z: read_i16(&raw, 16) as f32 / 16.0,
        };

        let orientation = Quaternion {
            w: read_i16(&raw, 24) as f32 / 16384.0,
            x: read_i16(&raw, 26) as f32 / 16384.0,
            y: read_i16(&raw, 28) as f32 / 16384.0,
            z: read_i16(&raw, 30) as f32 / 16384.0,
        };

        let linear_acceleration = Vector3 {
            x: read_i16(&raw, 32) as f32 / 100.0,
            y: read_i16(&raw, 34) as f32 / 100.0,
            z: read_i16(&raw, 36) as f32 / 100.0,
        };

        Ok(ImuData {
            orientation,
            angular_velocity,
            acceleration,
            linear_acceleration,
            calibration: Calibration {
                system: (calibration >> 6) & 0x03,
                gyroscope: (calibration >> 4) & 0x03,
                accelerometer: (calibration >> 2) & 0x03,
                magnetometer: calibration & 0x03,
            },
        })
    }
}

fn read_i16(data: &[u8; DATA_LENGTH], offset: usize) -> i16 {
    i16::from_le_bytes([data[offset], data[offset + 1]])
}