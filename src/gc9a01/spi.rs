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
