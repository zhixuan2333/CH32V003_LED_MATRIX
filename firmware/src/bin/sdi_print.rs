#![no_std]
#![no_main]

//! SDI debug print

use ch32_hal::delay::Delay;
use embassy_executor::Spawner;
use embassy_time::{Duration, Timer};
use hal::println;
use {ch32_hal as hal, panic_halt as _};

#[embassy_executor::main(entry = "qingke_rt::entry")]
async fn main(spawner: Spawner) -> ! {
    hal::debug::SDIPrint::enable();
    let mut config = hal::Config::default();
    config.rcc = hal::rcc::Config::SYSCLK_FREQ_48MHZ_HSI;
    let p = hal::init(config);

    println!("hello world!");

    println!("Flash size: {}kb", hal::signature::flash_size_kb());
    println!("Chip UID: {:x?}", hal::signature::unique_id());
    let chip_id = hal::signature::chip_id();
    println!("Chip {}, DevID: 0x{:x}", chip_id.name(), chip_id.dev_id());
    println!("Clocks: {:?}", hal::rcc::clocks());

    loop {
        println!("hello world!");
        Timer::after_millis(1000).await;
        // qingke::riscv::asm::delay(Duration::from_millis(1000).as_ticks() as u32);
    }
}
