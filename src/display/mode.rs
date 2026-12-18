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

use super::types::PixelFormat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisplayMode {
    pub width: u32,
    pub height: u32,
    pub refresh_rate_millihz: u32,
    pub format: PixelFormat,
}

impl DisplayMode {
    pub fn new(
        width: u32,
        height: u32,
        refresh_rate_millihz: u32,
        format: PixelFormat,
    ) -> Self {
        Self {
            width,
            height,
            refresh_rate_millihz,
            format,
        }
    }

    pub fn refresh_rate_hz(&self) -> f32 {
        self.refresh_rate_millihz as f32 / 1000.0
    }

    pub fn framebuffer_size(&self) -> usize {
        self.width as usize
            * self.height as usize
            * self.format.bytes_per_pixel()
    }

    pub fn is_valid(&self) -> bool {
        self.width > 0
            && self.height > 0
            && self.refresh_rate_millihz > 0
    }
}