//! House greeter firmware.
//!
//! Watches the door with an HC-SR04 distance sensor and reads a push-to-talk
//! button, then reports what happened to the agent as one line of text per
//! event over USB serial (57600 baud). See ../README.md for the protocol.
//!
//! Wiring (Arduino Uno):
//!   D2  -> HC-SR04 TRIG
//!   D3  <- HC-SR04 ECHO
//!   D4  <- push button to GND (uses the internal pull-up)
//!   D13 -> on-board LED, lit while someone is at the door
//!
//! It only measures distance. It never knows who is there.
#![no_std]
#![no_main]

use arduino_hal::prelude::*;
use panic_halt as _;

/// Closer than this counts as "someone is at the door".
const NEAR_CM: u16 = 100;
/// How many readings in a row must agree before we change our mind.
/// Stops one noisy reading from causing a false arrival.
const READINGS_TO_CHANGE: u8 = 3;
/// Pause between loops. The HC-SR04 wants at least 60 ms between pings,
/// and it also debounces the button.
const LOOP_MS: u32 = 60;
/// Timer1 counts every 4 µs (16 MHz / 64), so 50_000 counts is 200 ms.
const TIMEOUT_COUNTS: u16 = 50_000;

#[arduino_hal::entry]
fn main() -> ! {
    let dp = arduino_hal::Peripherals::take().unwrap();
    let pins = arduino_hal::pins!(dp);
    let mut serial = arduino_hal::default_serial!(dp, pins, 57600);

    let mut led = pins.d13.into_output();
    let mut trig = pins.d2.into_output();
    let echo = pins.d3; // inputs by default
    let button = pins.d4.into_pull_up_input();

    let timer1 = dp.TC1;
    timer1.tccr1b().write(|w| w.cs1().prescale_64());

    // Returns the distance in cm, or None if nothing echoed back in time.
    let mut distance_cm = || -> Option<u16> {
        timer1.tcnt1().write(|w| w.set(0));
        trig.set_high();
        arduino_hal::delay_us(10);
        trig.set_low();

        while echo.is_low() {
            if timer1.tcnt1().read().bits() >= TIMEOUT_COUNTS {
                return None;
            }
        }
        timer1.tcnt1().write(|w| w.set(0));
        while echo.is_high() {
            if timer1.tcnt1().read().bits() >= TIMEOUT_COUNTS {
                return None;
            }
        }
        let micros = timer1.tcnt1().read().bits().saturating_mul(4);
        Some(micros / 58) // sound covers ~1 cm out and back every 58 µs
    };

    ufmt::uwriteln!(&mut serial, "ready\r").unwrap_infallible();

    let mut present = false;
    let mut disagreeing: u8 = 0;
    let mut was_pressed = false;

    loop {
        // Presence: only flip after several readings agree.
        let near = matches!(distance_cm(), Some(cm) if cm < NEAR_CM);
        if near == present {
            disagreeing = 0;
        } else {
            disagreeing += 1;
            if disagreeing >= READINGS_TO_CHANGE {
                present = near;
                disagreeing = 0;
                if present {
                    led.set_high();
                    ufmt::uwriteln!(&mut serial, "arrival\r").unwrap_infallible();
                } else {
                    led.set_low();
                    ufmt::uwriteln!(&mut serial, "clear\r").unwrap_infallible();
                }
            }
        }

        // Push-to-talk: the button pulls the pin low while it is held.
        let pressed = button.is_low();
        if pressed != was_pressed {
            was_pressed = pressed;
            if pressed {
                ufmt::uwriteln!(&mut serial, "ptt down\r").unwrap_infallible();
            } else {
                ufmt::uwriteln!(&mut serial, "ptt up\r").unwrap_infallible();
            }
        }

        arduino_hal::delay_ms(LOOP_MS);
    }
}
