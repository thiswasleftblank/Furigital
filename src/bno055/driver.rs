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

use std::thread::sleep;
use std::time::Duration;

use rppal::i2c::I2c;

use super::registers::*;
use super::ImuError;

pub(crate) struct Bno055Driver {
    i2c: I2c,
}

impl Bno055Driver {
    pub(crate) fn new() -> Result<Self, ImuError> {
        let mut i2c = I2c::new()?;
        i2c.set_slave_address(DEFAULT_ADDRESS)?;

        let mut driver = Self { i2c };
        driver.wait_for_chip()?;

        Ok(driver)
    }

    fn wait_for_chip(&mut self) -> Result<(), ImuError> {
        for _ in 0..10 {
            let id = self.read_register(CHIP_ID)?;

            if id == CHIP_ID_VALUE {
                return Ok(());
            }

            sleep(Duration::from_millis(10));
        }

        Err(ImuError::InvalidChipId(self.read_register(CHIP_ID)?))
    }

    pub(crate) fn read_register(&mut self, register: u8) -> Result<u8, ImuError> {
        let mut data = [0u8; 1];
        self.i2c.write_read(&[register], &mut data)?;
        Ok(data[0])
    }

    pub(crate) fn read_registers(
        &mut self,
        register: u8,
        data: &mut [u8],
    ) -> Result<(), ImuError> {
        self.i2c.write_read(&[register], data)?;
        Ok(())
    }

    pub(crate) fn write_register(
        &mut self,
        register: u8,
        value: u8,
    ) -> Result<(), ImuError> {
        self.i2c.write(&[register, value])?;
        Ok(())
    }

    pub(crate) fn configure(&mut self) -> Result<(), ImuError> {
        self.write_register(PAGE_ID, 0)?;
        self.write_register(OPR_MODE, CONFIG_MODE)?;
        sleep(Duration::from_millis(25));

        self.write_register(PWR_MODE, NORMAL_POWER)?;
        sleep(Duration::from_millis(10));

        self.write_register(UNIT_SEL, 0x00)?;
        self.write_register(OPR_MODE, NDOF_MODE)?;
        sleep(Duration::from_millis(20));

        Ok(())
    }

    pub(crate) fn read_data(&mut self) -> Result<[u8; DATA_LENGTH], ImuError> {
        let mut data = [0u8; DATA_LENGTH];
        self.read_registers(DATA_START, &mut data)?;
        Ok(data)
    }

    pub(crate) fn read_calibration(&mut self) -> Result<u8, ImuError> {
        self.read_register(CALIB_STAT)
    }
}
