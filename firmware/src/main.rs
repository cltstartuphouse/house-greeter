//! House greeter firmware for the Arduino UNO Q's microcontroller (STM32U585).
//!
//! Watches the door with an HC-SR04 distance sensor and reads a push-to-talk
//! button, then reports each event as one line of text to the board's Linux
//! side over the internal serial link (LPUART1, /dev/ttyHS1 on Linux, 115200
//! baud). See ../README.md for the protocol.
//!
//! Wiring (UNO Q header pin -> STM32 pin):
//!   D2  -> PB3   HC-SR04 TRIG
//!   D3  <- PB0   HC-SR04 ECHO
//!   D4  <- PA12  push button to GND (uses the internal pull-up)
//!   LED3 green (PH11, on the board): lit while someone is at the door
//!
//! It only measures distance. It never knows who is there.
#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::{Input, Level, Output, Pull, Speed};
use embassy_stm32::mode::Async;
use embassy_stm32::usart::{self, UartTx};
use embassy_stm32::{bind_interrupts, interrupt};
use embassy_time::{Duration, Instant, Timer, with_timeout};
use panic_halt as _;

/// Closer than this counts as "someone is at the door".
const NEAR_CM: u64 = 100;
/// How many readings in a row must agree before we change our mind.
/// Stops one noisy reading from causing a false arrival.
const READINGS_TO_CHANGE: u8 = 3;
/// Pause between loops. The HC-SR04 wants at least 60 ms between pings,
/// and it also debounces the button.
const LOOP_MS: u64 = 60;
/// The HC-SR04's echo pulse lasts at most ~38 ms; longer means nothing is there.
const ECHO_TIMEOUT: Duration = Duration::from_millis(40);
/// Baud rate of the link to Linux. The agent opens /dev/ttyHS1 at the same rate.
const BAUD: u32 = 115_200;

bind_interrupts!(struct Irqs {
  EXTI0 => exti::InterruptHandler<interrupt::typelevel::EXTI0>;
});

#[embassy_executor::main]
async fn main(_spawner: Spawner) -> ! {
  let p = embassy_stm32::init(Default::default());

  let mut link_config = usart::Config::default();
  link_config.baudrate = BAUD;
  let mut link = UartTx::new_blocking(p.LPUART1, p.PG7, link_config).unwrap();
  let mut send = |line: &str| {
    // A write only fails on a misconfigured UART; there's no one to tell, so carry on.
    let _ = link.blocking_write(line.as_bytes());
    let _ = link.blocking_write(b"\n");
  };

  // The board's LEDs are active-low: High is off.
  let mut led = Output::new(
    p.PH11,
    Level::High,
    Speed::Low,
  );
  let mut trig = Output::new(p.PB3, Level::Low, Speed::Low);
  let mut echo = ExtiInput::new(
    p.PB0,
    p.EXTI0,
    Pull::None,
    Irqs,
  );
  let button = Input::new(p.PA12, Pull::Up);

  send("ready");

  let mut present = false;
  let mut disagreeing: u8 = 0;
  let mut was_pressed = false;

  loop {
    // Presence: only flip after several readings agree.
    let near = matches!(distance_cm(&mut trig, &mut echo).await, Some(cm) if cm < NEAR_CM);
    if near == present {
      disagreeing = 0;
    } else {
      disagreeing += 1;
      if disagreeing >= READINGS_TO_CHANGE {
        present = near;
        disagreeing = 0;
        if present {
          led.set_low();
          send("arrival");
        } else {
          led.set_high();
          send("clear");
        }
      }
    }

    // Push-to-talk: the button pulls the pin low while it is held.
    let pressed = button.is_low();
    if pressed != was_pressed {
      was_pressed = pressed;
      send(if pressed { "ptt down" } else { "ptt up" });
    }

    Timer::after_millis(LOOP_MS).await;
  }
}

/// One HC-SR04 ping. Returns the distance in cm, or None if nothing echoed back in time.
async fn distance_cm(trig: &mut Output<'_>, echo: &mut ExtiInput<'_, Async>) -> Option<u64> {
  trig.set_high();
  Timer::after_micros(10).await;
  trig.set_low();

  with_timeout(
    ECHO_TIMEOUT,
    echo.wait_for_rising_edge(),
  )
  .await
  .ok()?;
  let start = Instant::now();
  with_timeout(
    ECHO_TIMEOUT,
    echo.wait_for_falling_edge(),
  )
  .await
  .ok()?;
  // Sound covers ~1 cm out and back every 58 µs.
  Some(start.elapsed().as_micros() / 58)
}
