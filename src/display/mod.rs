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
