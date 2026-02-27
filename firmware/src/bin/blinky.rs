#![no_std]
#![no_main]
#![feature(type_alias_impl_trait)]
#![feature(impl_trait_in_assoc_type)]

use hal::delay::Delay;
use hal::gpio::{Level, Output};
use {ch32_hal as hal, panic_halt as _};

#[qingke_rt::entry]
fn main() -> ! {
    hal::debug::SDIPrint::enable();
    hal::println!("Before init1");

    let mut config = hal::Config::default();
    hal::println!("Before init2");

    config.rcc = hal::rcc::Config::SYSCLK_FREQ_48MHZ_HSI;
    hal::println!("Before init3");

    let p = hal::init(config);
    hal::println!("toggle!4");

    let mut delay = Delay;
    hal::println!("toggle!5");

    let mut led = Output::new(p.PD4, Level::High, Default::default());
    hal::println!("toggle!6");

    loop {
        led.toggle();

        delay.delay_ms(1000);
        hal::println!("toggle!");
        // let val = hal::pac::SYSTICK.cnt().read();
        // hal::println!("systick: {}", val);
    }
}
