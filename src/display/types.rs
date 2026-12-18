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

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DisplayId(pub u32);

impl fmt::Display for DisplayId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DisplayInterface {
    SPI,
    HDMI,
    DisplayPort,
    Virtual,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelFormat {
    RGB565,
    RGB888,
    XRGB8888,
}

impl PixelFormat {
    pub fn bytes_per_pixel(&self) -> usize {
        match self {
            Self::RGB565 => 2,
            Self::RGB888 => 3,
            Self::XRGB8888 => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionStatus {
    Connected,
    Disconnected,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rotation {
    Normal,
    Clockwise90,
    UpsideDown,
    CounterClockwise90,
}

#[derive(Debug)]
pub enum DisplayError {
    Io(std::io::Error),
    InvalidMode,
    InvalidFramebuffer,
    DisplayNotFound(DisplayId),
    UnsupportedOperation,
    InitializationFailed(String),
    PresentationFailed(String),
}

impl From<std::io::Error> for DisplayError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl fmt::Display for DisplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {}", e),
            Self::InvalidMode => write!(f, "Invalid display mode"),
            Self::InvalidFramebuffer => write!(f, "Invalid framebuffer"),
            Self::DisplayNotFound(id) => write!(f, "Display {} not found", id),
            Self::UnsupportedOperation => write!(f, "Unsupported operation"),
            Self::InitializationFailed(e) => write!(f, "Initialization failed: {}", e),
            Self::PresentationFailed(e) => write!(f, "Presentation failed: {}", e),
        }
    }
}

impl std::error::Error for DisplayError {}