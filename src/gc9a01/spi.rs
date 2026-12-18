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

use spidev::{Spidev, SpidevOptions, SpiModeFlags};
use std::io;

pub struct SpiConnection {
    device: Spidev,
}

impl SpiConnection {
    pub fn init(path: &str) -> io::Result<Self> {
        let mut device = Spidev::open(path)?;

        let options = SpidevOptions::new()
            .bits_per_word(8)
            .max_speed_hz(80_000_000)
            .mode(SpiModeFlags::SPI_MODE_0)
            .build();

        device.configure(&options)?;

        Ok(Self { device })
    }

    pub fn device(&mut self) -> &mut Spidev {
        &mut self.device
    }
}

impl std::io::Write for SpiConnection {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        std::io::Write::write(&mut self.device, buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        std::io::Write::flush(&mut self.device)
    }
}
