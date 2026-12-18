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

use std::error::Error;
use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rppal::gpio::{Gpio, OutputPin as RppalOutputPin};

mod display;
mod gc9a01;

use display::types::DisplayId;
use display::Display;
use gc9a01::driver::OutputPin as GcOutputPin;
use gc9a01::hal::Gc9a01Display;
use gc9a01::spi::SpiConnection;

mod bno055;

const DC_PIN: u8 = 24;
const RESET_PIN: u8 = 26;

const RED: u16 = 0xF800;
const GREEN: u16 = 0x07E0;
const BLUE: u16 = 0x001F;

struct GpioOutputPin {
    pin: Arc<Mutex<RppalOutputPin>>,
}

impl GpioOutputPin {
    fn new(pin: u8, initial_high: bool) -> Result<Self, Box<dyn Error>> {
        let gpio_pin = Gpio::new()?.get(pin)?;

        let output = if initial_high {
            gpio_pin.into_output_high()
        } else {
            gpio_pin.into_output_low()
        };

        Ok(Self {
            pin: Arc::new(Mutex::new(output)),
        })
    }
}

impl Clone for GpioOutputPin {
    fn clone(&self) -> Self {
        Self {
            pin: Arc::clone(&self.pin),
        }
    }
}

impl GcOutputPin for GpioOutputPin {
    fn set_high(&mut self) -> io::Result<()> {
        self.pin
            .lock()
            .map_err(|_| io::Error::other("GPIO mutex poisoned"))?
            .set_high();
        Ok(())
    }

    fn set_low(&mut self) -> io::Result<()> {
        self.pin
            .lock()
            .map_err(|_| io::Error::other("GPIO mutex poisoned"))?
            .set_low();
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn Error>> {

    println!("Initializing IMU...");
    let mut imu = bno055::Bno055::init()?;

    println!("Furigital live display test");
    println!("Initializing GPIO...");

    let dc = GpioOutputPin::new(DC_PIN, true)?;
    let mut reset = GpioOutputPin::new(RESET_PIN, true)?;

    println!("Pulsing shared hardware reset...");

    reset.set_low()?;
    std::thread::sleep(Duration::from_millis(20));
    reset.set_high()?;
    std::thread::sleep(Duration::from_millis(120));

    println!("Opening SPI devices...");

    let left_spi = SpiConnection::init("/dev/spidev0.0")?;
    let right_spi = SpiConnection::init("/dev/spidev0.1")?;

    println!("Initializing displays...");

    let mut left = Gc9a01Display::init(
        DisplayId(0),
        "Left Display".to_string(),
        left_spi,
        dc.clone(),
        reset.clone(),
    )
    .map_err(|e| io::Error::other(format!("Left display: {e:?}")))?;

    let mut right = Gc9a01Display::init(
        DisplayId(1),
        "Right Display".to_string(),
        right_spi,
        dc.clone(),
        reset.clone(),
    )
    .map_err(|e| io::Error::other(format!("Right display: {e:?}")))?;

    println!("Both displays initialized.");
    println!("Starting RGB cycle. Press Ctrl+C to stop.");

    let colors = [RED, GREEN, BLUE];

    let mut frame = 0usize;

    loop {
        let left_color = colors[(frame + 1) % 3];
        let right_color = colors[(frame + 2) % 3];

        left.framebuffer_mut().clear(left_color);
        right.framebuffer_mut().clear(right_color);

        left.present()
            .map_err(|e| io::Error::other(format!("Left present: {e:?}")))?;

        right.present()
            .map_err(|e| io::Error::other(format!("Right present: {e:?}")))?;

        println!(
            "Frame {}: Left = {:04X}, Right = {:04X}",
            frame,
            left_color,
            right_color
        );

        frame = (frame + 1) % 3;
    }
}
