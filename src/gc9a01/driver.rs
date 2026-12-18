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

use std::io::{self, Write};
use crate::gc9a01::registers::*;

pub trait OutputPin {
    fn set_high(&mut self) -> io::Result<()>;
    fn set_low(&mut self) -> io::Result<()>;
}

pub struct Gc9a01Driver<S, D, R> {
    spi: S,
    dc: D,
    reset: R,
}

impl<S, D, R> Gc9a01Driver<S, D, R>
where
    S: Write,
    D: OutputPin,
    R: OutputPin,
{
    pub fn new(spi: S, dc: D, reset: R) -> Self {
        Self { spi, dc, reset }
    }

    pub fn reset(&mut self) -> io::Result<()> {
        self.reset.set_low()?;
        std::thread::sleep(std::time::Duration::from_millis(20));
        self.reset.set_high()?;
        std::thread::sleep(std::time::Duration::from_millis(120));
        Ok(())
    }

    pub fn command(&mut self, command: u8) -> io::Result<()> {
        self.dc.set_low()?;
        self.spi.write_all(&[command])?;
        Ok(())
    }

    pub fn data(&mut self, data: &[u8]) -> io::Result<()> {
        self.dc.set_high()?;
        self.spi.write_all(data)?;
        Ok(())
    }

    pub fn command_data(
        &mut self,
        command: u8,
        data: &[u8],
    ) -> io::Result<()> {
        self.command(command)?;
        if !data.is_empty() {
            self.data(data)?;
        }
        Ok(())
    }

    pub fn set_window(
        &mut self,
        x0: u16,
        y0: u16,
        x1: u16,
        y1: u16,
    ) -> io::Result<()> {
        self.command_data(
            CASET,
            &[
                (x0 >> 8) as u8,
                x0 as u8,
                (x1 >> 8) as u8,
                x1 as u8,
            ],
        )?;

        self.command_data(
            RASET,
            &[
                (y0 >> 8) as u8,
                y0 as u8,
                (y1 >> 8) as u8,
                y1 as u8,
            ],
        )?;

        self.command(RAMWR)?;
        Ok(())
    }

    pub fn write_pixels(
        &mut self,
        pixels: &[u16],
    ) -> io::Result<()> {
        self.dc.set_high()?;

        let mut buffer = Vec::with_capacity(pixels.len() * 2);

        for pixel in pixels {
            buffer.push((pixel >> 8) as u8);
            buffer.push(*pixel as u8);
        }

        self.spi.write_all(&buffer)?;
        Ok(())
    }


    pub fn initialize(&mut self) -> io::Result<()> {
        self.command(0xEF)?;

        self.command_data(0xEB, &[0x14])?;

        self.command(0xFE)?;
        self.command(0xEF)?;

        self.command_data(0xEB, &[0x14])?;

        self.command_data(0x84, &[0x40])?;
        self.command_data(0x85, &[0xFF])?;
        self.command_data(0x86, &[0xFF])?;
        self.command_data(0x87, &[0xFF])?;
        self.command_data(0x88, &[0x0A])?;
        self.command_data(0x89, &[0x21])?;
        self.command_data(0x8A, &[0x00])?;
        self.command_data(0x8B, &[0x80])?;
        self.command_data(0x8C, &[0x01])?;
        self.command_data(0x8D, &[0x01])?;
        self.command_data(0x8E, &[0xFF])?;
        self.command_data(0x8F, &[0xFF])?;

        self.command_data(0xB6, &[0x00, 0x00])?;

        self.command_data(0x36, &[0x48])?;
        self.command_data(0x3A, &[0x05])?;

        self.command_data(0x90, &[0x08, 0x08, 0x08, 0x08])?;

        self.command_data(0xBD, &[0x06])?;
        self.command_data(0xBC, &[0x00])?;

        self.command_data(0xFF, &[0x60, 0x01, 0x04])?;

        self.command_data(0xC3, &[0x13])?;
        self.command_data(0xC4, &[0x13])?;
        self.command_data(0xC9, &[0x22])?;

        self.command_data(0xBE, &[0x11])?;
        self.command_data(0xE1, &[0x10, 0x0E])?;
        self.command_data(0xDF, &[0x21, 0x0C, 0x02])?;

        self.command_data(0xF0, &[0x45, 0x09, 0x08, 0x08, 0x26, 0x2A])?;
        self.command_data(0xF1, &[0x43, 0x70, 0x72, 0x36, 0x37, 0x6F])?;
        self.command_data(0xF2, &[0x45, 0x09, 0x08, 0x08, 0x26, 0x2A])?;
        self.command_data(0xF3, &[0x43, 0x70, 0x72, 0x36, 0x37, 0x6F])?;

        self.command_data(0xED, &[0x1B, 0x0B])?;
        self.command_data(0xAE, &[0x77])?;
        self.command_data(0xCD, &[0x63])?;

        self.command_data(0xE8, &[0x34])?;

        self.command_data(
            0x62,
            &[
                0x18, 0x0D, 0x71, 0xED, 0x70, 0x70,
                0x18, 0x0F, 0x71, 0xEF, 0x70, 0x70,
            ],
        )?;

        self.command_data(
            0x63,
            &[
                0x18, 0x11, 0x71, 0xF1, 0x70, 0x70,
                0x18, 0x13, 0x71, 0xF3, 0x70, 0x70,
            ],
        )?;

        self.command_data(
            0x64,
            &[0x28, 0x29, 0xF1, 0x01, 0xF1, 0x00, 0x07],
        )?;

        self.command_data(
            0x66,
            &[
                0x3C, 0x00, 0xCD, 0x67, 0x45,
                0x45, 0x10, 0x00, 0x00, 0x00,
            ],
        )?;

        self.command_data(
            0x67,
            &[
                0x00, 0x3C, 0x00, 0x00, 0x00,
                0x01, 0x54, 0x10, 0x32, 0x98,
            ],
        )?;

        self.command_data(
            0x74,
            &[0x10, 0x85, 0x80, 0x00, 0x00, 0x4E, 0x00],
        )?;

        self.command_data(0x98, &[0x3E, 0x07])?;

        self.command(0x35)?;
        self.command(0x21)?;

        self.command(0x11)?;
        std::thread::sleep(std::time::Duration::from_millis(150));

        self.command(0x29)?;
        std::thread::sleep(std::time::Duration::from_millis(150));

        Ok(())
    }

    pub fn into_parts(self) -> (S, D, R) {
        (self.spi, self.dc, self.reset)
    }
}
