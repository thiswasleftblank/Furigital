use super::mode::DisplayMode;
use super::types::{DisplayError, PixelFormat};

pub struct Framebuffer {
    mode: DisplayMode,
    pixels: Vec<u16>,
    frame_number: u64,
}

impl Framebuffer {
    pub fn new(mode: DisplayMode) -> Result<Self, DisplayError> {
        if !mode.is_valid() || mode.format != PixelFormat::RGB565 {
            return Err(DisplayError::InvalidFramebuffer);
        }

        let size = (mode.width as usize)
            .checked_mul(mode.height as usize)
            .ok_or(DisplayError::InvalidFramebuffer)?;

        Ok(Self {
            mode,
            pixels: vec![0; size],
            frame_number: 0,
        })
    }

    pub fn mode(&self) -> &DisplayMode {
        &self.mode
    }

    pub fn width(&self) -> u32 {
        self.mode.width
    }

    pub fn height(&self) -> u32 {
        self.mode.height
    }

    pub fn pixels(&self) -> &[u16] {
        &self.pixels
    }

    pub fn pixels_mut(&mut self) -> &mut [u16] {
        &mut self.pixels
    }

    pub fn frame_number(&self) -> u64 {
        self.frame_number
    }

    pub fn mark_presented(&mut self) {
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    pub fn clear(&mut self, color: u16) {
        self.pixels.fill(color);
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: u16) {
        if x >= self.mode.width || y >= self.mode.height {
            return;
        }

        let index = y as usize * self.mode.width as usize + x as usize;
        self.pixels[index] = color;
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Option<u16> {
        if x >= self.mode.width || y >= self.mode.height {
            return None;
        }

        let index = y as usize * self.mode.width as usize + x as usize;
        Some(self.pixels[index])
    }

    pub fn replace(&mut self, pixels: &[u16]) -> Result<(), DisplayError> {
        if pixels.len() != self.pixels.len() {
            return Err(DisplayError::InvalidFramebuffer);
        }

        self.pixels.copy_from_slice(pixels);
        Ok(())
    }
}