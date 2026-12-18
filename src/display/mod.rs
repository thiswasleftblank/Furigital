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

pub mod framebuffer;
pub mod manager;
pub mod mode;
pub mod types;

pub use framebuffer::Framebuffer;
pub use manager::DisplayManager;
pub use mode::DisplayMode;
pub use types::{
    ConnectionStatus,
    DisplayError,
    DisplayId,
    DisplayInterface,
    PixelFormat,
    Rotation,
};

pub struct DisplayInfo {
    pub id: DisplayId,
    pub name: String,
    pub interface: DisplayInterface,
    pub status: ConnectionStatus,
    pub physical_width_mm: Option<u32>,
    pub physical_height_mm: Option<u32>,
    pub rotation: Rotation,
    pub current_mode: DisplayMode,
    pub supported_modes: Vec<DisplayMode>,
}

pub trait Display: Send {
    fn info(&self) -> &DisplayInfo;
    fn framebuffer(&self) -> &Framebuffer;
    fn framebuffer_mut(&mut self) -> &mut Framebuffer;
    fn present(&mut self) -> Result<(), DisplayError>;
    fn set_mode(&mut self, mode: DisplayMode) -> Result<(), DisplayError>;
}
