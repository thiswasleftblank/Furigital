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

use std::io::Write;

use crate::display::framebuffer::Framebuffer;
use crate::display::mode::DisplayMode;
use crate::display::types::{
    ConnectionStatus,
    DisplayError,
    DisplayId,
    DisplayInterface,
    PixelFormat,
    Rotation,
};
use crate::display::DisplayInfo;
use crate::display::Display;

use crate::gc9a01::driver::{Gc9a01Driver, OutputPin};

pub struct Gc9a01Display<S, D, R> {
    info: DisplayInfo,
    framebuffer: Framebuffer,
    driver: Gc9a01Driver<S, D, R>,
}

impl<S, D, R> Gc9a01Display<S, D, R>
where
    S: Write,
    D: OutputPin,
    R: OutputPin,
{
    pub fn init(
        id: DisplayId,
        name: String,
        spi: S,
        dc: D,
        reset: R,
    ) -> Result<Self, DisplayError> {
        let mode = DisplayMode::new(
            240,
            240,
            60_000,
            PixelFormat::RGB565,
        );

        let mut driver = Gc9a01Driver::new(spi, dc, reset);

        driver.initialize().map_err(DisplayError::Io)?;

        let framebuffer = Framebuffer::new(mode)
            .map_err(|_| DisplayError::InvalidFramebuffer)?;

        let info = DisplayInfo {
            id,
            name,
            interface: DisplayInterface::SPI,
            status: ConnectionStatus::Connected,
            physical_width_mm: None,
            physical_height_mm: None,
            rotation: Rotation::Normal,
            current_mode: mode,
            supported_modes: vec![mode],
        };

        Ok(Self {
            info,
            framebuffer,
            driver,
        })
    }
}

impl<S, D, R> Display for Gc9a01Display<S, D, R>
where
    S: Write + Send,
    D: OutputPin + Send,
    R: OutputPin + Send,
{
    fn info(&self) -> &DisplayInfo {
        &self.info
    }

    fn framebuffer(&self) -> &Framebuffer {
        &self.framebuffer
    }

    fn framebuffer_mut(&mut self) -> &mut Framebuffer {
        &mut self.framebuffer
    }

    fn present(&mut self) -> Result<(), DisplayError> {
        self.driver
            .set_window(0, 0, 239, 239)
            .map_err(DisplayError::Io)?;

        self.driver
            .write_pixels(self.framebuffer.pixels())
            .map_err(DisplayError::Io)?;

        self.framebuffer.mark_presented();

        Ok(())
    }

    fn set_mode(
        &mut self,
        mode: DisplayMode,
    ) -> Result<(), DisplayError> {
        if !self.info.supported_modes.contains(&mode) {
            return Err(DisplayError::InvalidMode);
        }

        self.info.current_mode = mode;
        Ok(())
    }
}
