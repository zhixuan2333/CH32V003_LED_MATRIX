#![no_std]
#![no_main]
#![feature(type_alias_impl_trait)]
#![feature(impl_trait_in_assoc_type)]

use embassy_executor::Spawner;
use hal::delay::Delay;
use hal::gpio::{Level, Output};
use hal::println;
use hal::usart::UartTx;
use {ch32_hal as hal, panic_halt as _};

#[embassy_executor::main(entry = "qingke_rt::entry")]
async fn main(spawner: Spawner) -> ! {
    hal::debug::SDIPrint::enable();
    let mut config = hal::Config::default();
    config.rcc = hal::rcc::Config::SYSCLK_FREQ_48MHZ_HSI;
    let p = hal::init(config);

    let mut uart = UartTx::new_blocking(p.USART1, p.PD5, Default::default()).unwrap();

    println!("dev init ok");

    uart.blocking_write(b"Hello, world!\r\n").unwrap();
    let mut led = Output::new(p.PD4, Level::Low, Default::default());
    // let led_1 = Output::new(p.PD5, Level::Low, Default::default());


    // spawner.spawn(led_blink(led_1)).unwrap();
    let mut delay = Delay;

    loop {
        led.toggle();

        let e = uart.blocking_write(b"Hello, world!\r\n");

        delay.delay_ms(1000);
    }
}

#[embassy_executor::task]
async fn led_blink(mut led: Output<'static>) {
    loop {
        led.toggle();
        Delay.delay_ms(1000);
    }
}
