//! Cardputer hardware bring-up image.
//!
//! This intentionally does only two things for the first flash: proves that Rust
//! can drive the built-in display and proves that every keyboard position scans.

use anyhow::Result;
use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::Rgb565,
    prelude::*,
    primitives::{PrimitiveStyleBuilder, Rectangle},
    text::Text,
};
use esp_idf_hal::{
    delay::{Ets, FreeRtos},
    gpio::{AnyIOPin, AnyInputPin, AnyOutputPin, Input, Output, OutputPin as _, PinDriver, Pull},
    peripherals::Peripherals,
    spi::{config::Config as SpiConfig, SpiDeviceDriver, SpiDriver, SpiDriverConfig},
};
use esp_idf_svc::log::EspLogger;

const WIDTH: usize = 240;
const HEIGHT: usize = 135;

fn main() -> Result<()> {
    esp_idf_svc::sys::link_patches();
    EspLogger::initialize_default();
    log::info!("Cardputer PDA hardware test starting");

    let peripherals = Peripherals::take()?;

    // Original Cardputer display: SCK 36, MOSI 35, CS 37, D/C 34, reset 33, backlight 38.
    let spi = SpiDeviceDriver::new_single(
        peripherals.spi2,
        peripherals.pins.gpio36,
        peripherals.pins.gpio35,
        Option::<AnyInputPin>::None,
        Some(peripherals.pins.gpio37),
        &SpiDriverConfig::new(),
        &SpiConfig::new().baudrate(40_000_000.into()),
    )?;
    let dc = PinDriver::output(peripherals.pins.gpio34.downgrade_output())?;
    let reset = PinDriver::output(peripherals.pins.gpio33.downgrade_output())?;
    let mut backlight = PinDriver::output(peripherals.pins.gpio38)?;

    let mut screen = Screen::new(spi, dc, reset)?;
    backlight.set_high()?;

    let style = MonoTextStyle::new(&FONT_6X10, Rgb565::WHITE);
    screen.clear(Rgb565::new(0, 5, 9))?;
    Text::new("Cardputer PDA", Point::new(8, 18), style).draw(&mut screen)?;
    Text::new("Rust hardware test", Point::new(8, 34), style).draw(&mut screen)?;
    Text::new("Press every key", Point::new(8, 50), style).draw(&mut screen)?;
    screen.flush()?;

    let mut keyboard = Keyboard::new(
        [
            peripherals.pins.gpio8.into(),
            peripherals.pins.gpio9.into(),
            peripherals.pins.gpio11.into(),
        ],
        [
            peripherals.pins.gpio13.into(),
            peripherals.pins.gpio15.into(),
            peripherals.pins.gpio3.into(),
            peripherals.pins.gpio4.into(),
            peripherals.pins.gpio5.into(),
            peripherals.pins.gpio6.into(),
            peripherals.pins.gpio7.into(),
        ],
    )?;

    loop {
        let keys = keyboard.scan()?;
        let indicator = if keys.is_empty() {
            Rgb565::new(4, 9, 5)
        } else {
            Rgb565::new(0, 48, 12)
        };
        Rectangle::new(Point::new(8, 65), Size::new(224, 56))
            .into_styled(PrimitiveStyleBuilder::new().fill_color(indicator).build())
            .draw(&mut screen)?;
        let label = if keys.is_empty() {
            "Keyboard: ready"
        } else {
            "Keyboard: key detected!"
        };
        Text::new(label, Point::new(16, 96), style).draw(&mut screen)?;
        screen.flush()?;
        FreeRtos::delay_ms(35);
    }
}

/// Direct GPIO matrix scanner used only by the original Cardputer.
struct Keyboard<'d> {
    select: [PinDriver<'d, AnyOutputPin, Output>; 3],
    sense: [PinDriver<'d, AnyIOPin, Input>; 7],
}

impl<'d> Keyboard<'d> {
    fn new(select: [AnyOutputPin; 3], sense: [AnyIOPin; 7]) -> Result<Self> {
        let [s0, s1, s2] = select;
        let mut select = [
            PinDriver::output(s0)?,
            PinDriver::output(s1)?,
            PinDriver::output(s2)?,
        ];
        let [i0, i1, i2, i3, i4, i5, i6] = sense;
        let mut sense = [
            PinDriver::input(i0)?,
            PinDriver::input(i1)?,
            PinDriver::input(i2)?,
            PinDriver::input(i3)?,
            PinDriver::input(i4)?,
            PinDriver::input(i5)?,
            PinDriver::input(i6)?,
        ];
        for pin in &mut sense {
            pin.set_pull(Pull::Up)?;
        }
        for pin in &mut select {
            pin.set_low()?;
        }
        Ok(Self { select, sense })
    }

    fn scan(&mut self) -> Result<Vec<(u8, u8)>> {
        let mut pressed = Vec::new();
        for selection in 0_u8..8 {
            for (bit, pin) in self.select.iter_mut().enumerate() {
                pin.set_level(((selection & (1 << bit)) != 0).into())?;
            }
            Ets::delay_us(50);
            for (input, pin) in self.sense.iter().enumerate() {
                if pin.is_low() {
                    pressed.push((selection, input as u8));
                }
            }
        }
        Ok(pressed)
    }
}

/// Small RGB565 framebuffer and ST7789 transport.
struct Screen<'d> {
    spi: SpiDeviceDriver<'d, SpiDriver<'d>>,
    dc: PinDriver<'d, AnyOutputPin, Output>,
    pixels: Box<[Rgb565; WIDTH * HEIGHT]>,
}

impl<'d> Screen<'d> {
    fn new(
        spi: SpiDeviceDriver<'d, SpiDriver<'d>>,
        dc: PinDriver<'d, AnyOutputPin, Output>,
        mut reset: PinDriver<'d, AnyOutputPin, Output>,
    ) -> Result<Self> {
        reset.set_low()?;
        FreeRtos::delay_ms(20);
        reset.set_high()?;
        FreeRtos::delay_ms(120);
        let mut this = Self {
            spi,
            dc,
            pixels: Box::new([Rgb565::BLACK; WIDTH * HEIGHT]),
        };
        this.command(0x11, &[])?; // Sleep out
        FreeRtos::delay_ms(120);
        this.command(0x3A, &[0x55])?; // 16-bit RGB565
        this.command(0x36, &[0x60])?; // landscape, BGR
        this.command(0x21, &[])?; // inversion (required by this panel)
        this.command(0x29, &[])?; // display on
        Ok(this)
    }

    fn command(&mut self, command: u8, data: &[u8]) -> Result<()> {
        self.dc.set_low()?;
        self.spi.write(&[command])?;
        if !data.is_empty() {
            self.dc.set_high()?;
            self.spi.write(data)?;
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<()> {
        // The 240x135 viewport is offset within the controller's 240x320 memory.
        self.command(0x2A, &[0, 40, 1, 23])?;
        self.command(0x2B, &[0, 53, 0, 187])?;
        self.dc.set_low()?;
        self.spi.write(&[0x2C])?;
        self.dc.set_high()?;
        for chunk in self.pixels.chunks(512) {
            let mut bytes = [0_u8; 1024];
            for (index, pixel) in chunk.iter().enumerate() {
                let raw = pixel.into_storage();
                bytes[index * 2] = (raw >> 8) as u8;
                bytes[index * 2 + 1] = raw as u8;
            }
            self.spi.write(&bytes[..chunk.len() * 2])?;
        }
        Ok(())
    }
}

impl OriginDimensions for Screen<'_> {
    fn size(&self) -> Size {
        Size::new(WIDTH as u32, HEIGHT as u32)
    }
}

impl DrawTarget for Screen<'_> {
    type Color = Rgb565;
    type Error = core::convert::Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = Pixel<Self::Color>>,
    {
        for Pixel(point, color) in pixels {
            if point.x >= 0 && point.y >= 0 {
                let (x, y) = (point.x as usize, point.y as usize);
                if x < WIDTH && y < HEIGHT {
                    self.pixels[y * WIDTH + x] = color;
                }
            }
        }
        Ok(())
    }
}
