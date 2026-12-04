//! Arduino MKR `WiFi` 1010 firmware that scrolls text across a DL1416 display.
//!
//! An MCP23017 I/O expander on a Waveshare board drives the display.
//!
//! | MKR         | MCP23017 | DL1416           |
//! |-------------|----------|------------------|
//! | D11 (PA08)  | SDA      |                  |
//! | D12 (PA09)  | SCL      |                  |
//! | VCC (3.3 V) | VCC      |                  |
//! | 5V          |          | V+ (18)          |
//! | GND         | GND      | V- (19)          |
//! |             | PA1-PA7  | D0-D6            |
//! |             | PB1, PB2 | A0 (10), A1 (11) |
//! |             | PB3      | /WR (8)          |
//! |             | PB4      | /CE (7)          |
//! |             | PB5      | /CU (9)          |
//!
//! Do not connect 5 V to the expander: the MKR pins are not 5 V tolerant.
#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use atsamd_hal as hal;
use defmt_rtt as _;
use panic_probe as _;

use core::convert::Infallible;
use embedded_hal::delay::DelayNs;
use embedded_hal::i2c::I2c;
use hal::clock::GenericClockController;
use hal::delay::Delay;
use hal::fugit::RateExtU32;
use hal::gpio::Pins;
use hal::pac::{CorePeripherals, Peripherals};
use hal::sercom::{Sercom0, i2c};

/// I2C address of the expander. The Waveshare board pulls all three address pins high.
const EXPANDER: u8 = 0x27;

/// Direction register of port A. The register of port B follows.
const IODIRA: u8 = 0x00;

/// Output latch of port A. The latch of port B follows.
const OLATA: u8 = 0x14;

/// Output latch of port B.
const OLATB: u8 = 0x15;

/// Display write strobe on port B, active low.
const WR: u8 = 1 << 3;

/// Display cursor select on port B. Low selects the cursor, high selects the character.
const CU: u8 = 1 << 5;

/// Text to scroll. The spaces move it fully in and out of the display.
const TEXT: &[u8] = b"    RUST EMBEDDED    ";

/// Time between two scroll steps, in milliseconds.
const STEP_MS: u32 = 350;

/// Sets up the board, then scrolls the text forever. Starts again after a bus error.
#[cortex_m_rt::entry]
fn main() -> ! {
    let mut peripherals = Peripherals::take().expect("peripherals are taken once, here");
    let core = CorePeripherals::take().expect("core peripherals are taken once, here");
    let mut clocks = GenericClockController::with_internal_32kosc(
        peripherals.gclk,
        &mut peripherals.pm,
        &mut peripherals.sysctrl,
        &mut peripherals.nvmctrl,
    );
    let gclk0 = clocks.gclk0();
    let pins = Pins::new(peripherals.port);

    let sercom0_clock = clocks
        .sercom0_core(&gclk0)
        .expect("SERCOM0 clock is free at startup");
    let pads = i2c::Pads::<Sercom0, _, _>::new(pins.pa08, pins.pa09);
    let mut i2c = i2c::Config::new(
        &peripherals.pm,
        peripherals.sercom0,
        pads,
        sercom0_clock.freq(),
    )
    .baud(100.kHz())
    .enable();

    let mut delay = Delay::new(core.SYST, &mut clocks);

    loop {
        let Err(error) = run(&mut i2c, &mut delay);
        defmt::error!("no access to the expander: {}", error);
        delay.delay_ms(STEP_MS);
    }
}

/// Scrolls [`TEXT`] again and again. Returns only if the bus fails.
///
/// # Errors
///
/// Returns the bus error if the expander does not respond.
fn run<I: I2c>(i2c: &mut I, delay: &mut impl DelayNs) -> Result<Infallible, I::Error> {
    init(i2c)?;

    loop {
        for text in TEXT.windows(4) {
            show(i2c, text)?;
            defmt::debug!("{=[u8]:a}", text);
            delay.delay_ms(STEP_MS);
        }
    }
}

/// Makes the display pins outputs.
///
/// Sets the latches first, so that the write strobe starts high. Chip enable stays low.
///
/// # Errors
///
/// Returns the bus error if the expander does not respond.
fn init<I: I2c>(i2c: &mut I) -> Result<(), I::Error> {
    i2c.write(EXPANDER, &[OLATA, 0, WR | CU])?;
    i2c.write(EXPANDER, &[IODIRA, 0b0000_0001, 0b1100_0001])
}

/// Shows the first four ASCII characters of `text`, the first one on the left.
///
/// Removes all cursors first: they have a random state at power-up and hide the characters.
///
/// # Errors
///
/// Returns the bus error if the expander does not respond.
fn show<I: I2c>(i2c: &mut I, text: &[u8]) -> Result<(), I::Error> {
    for digit in 0..4 {
        write_digit(i2c, digit, 0, 0)?;
    }

    // Digit 0 is on the right.
    for (digit, &character) in (0..4).rev().zip(text) {
        write_digit(i2c, digit, character, CU)?;
    }

    Ok(())
}

/// Writes 7 bits of data to a digit (0 to 3). `cu` is [`CU`] for a character, 0 for the cursor.
///
/// An I2C write takes much longer than the display timing (less than 1 µs), so no delays are
/// necessary.
///
/// # Errors
///
/// Returns the bus error if the expander does not respond.
fn write_digit<I: I2c>(i2c: &mut I, digit: u8, data: u8, cu: u8) -> Result<(), I::Error> {
    let control = (digit << 1) | cu;

    i2c.write(EXPANDER, &[OLATA, data << 1, control | WR])?;
    i2c.write(EXPANDER, &[OLATB, control])?;
    i2c.write(EXPANDER, &[OLATB, control | WR])
}
