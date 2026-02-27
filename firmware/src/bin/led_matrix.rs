#![no_std]
#![no_main]
#![feature(type_alias_impl_trait)]
#![feature(impl_trait_in_assoc_type)]

use ch32_hal::gpio::Speed;
use ch32_hal::usart::{self, Uart};
use ch32_hal::{bind_interrupts, peripherals};
use embassy_executor::Spawner;
use embassy_time::Timer;
use hal::gpio::{Level, Output};
use led_matrix::packet::PacketParser;
use {ch32_hal as hal, panic_halt as _};

bind_interrupts!(pub struct Irqs {
    USART1 => usart::InterruptHandler<peripherals::USART1>;
});

#[embassy_executor::main(entry = "qingke_rt::entry")]
async fn main(_spawner: Spawner) {
    // hal::debug::SDIPrint::enable();
    let mut config = hal::Config::default();
    config.rcc = hal::rcc::Config::SYSCLK_FREQ_48MHZ_HSI;
    let p = hal::init(config);

    // println!("LED MATRIX in embassy - By zhixuan");

    let mut config: usart::Config = Default::default();
    config.baudrate = 115200;

    let uart = Uart::new(p.USART1, p.PD6, p.PD5, Irqs, p.DMA1_CH4, p.DMA1_CH5, config).unwrap();

    let (mut uart_tx, mut uart_rx) = uart.split();

    let c_1 = Output::new(p.PC0, Level::High, Speed::Low);
    let c_2 = Output::new(p.PC1, Level::High, Speed::Low);
    let c_3 = Output::new(p.PC2, Level::High, Speed::Low);
    let c_4 = Output::new(p.PC3, Level::High, Speed::Low);
    let c_5 = Output::new(p.PC4, Level::High, Speed::Low);
    let c_6 = Output::new(p.PC5, Level::High, Speed::Low);
    let c_7 = Output::new(p.PC6, Level::High, Speed::Low);
    let c_8 = Output::new(p.PC7, Level::High, Speed::Low);

    let a_1 = Output::new(p.PD0, Level::Low, Speed::Low);
    let a_2 = Output::new(p.PD2, Level::Low, Speed::Low);
    let a_3 = Output::new(p.PD3, Level::Low, Speed::Low);
    let a_4 = Output::new(p.PD4, Level::Low, Speed::Low);

    let mut c_s = [c_1, c_2, c_3, c_4, c_5, c_6, c_7, c_8];
    let mut a_s = [a_1, a_2, a_3, a_4];

    local_full_check(&mut c_s, &mut a_s).await;

    let mut parser = PacketParser::new();
    let mut buffer = [0u8; 1];
    loop {
        let r = uart_rx.read(&mut buffer).await;
        match r {
            Ok(_) => {
                for d in buffer {
                    match parser.parse(d) {
                        Some(d) => {
                            // println!("get Packet: {:?}", d);
                            if d.ttl == 0 {
                                for i in 0..4 {
                                    let state = if d.a & (0x1 << i) > 0 { Level::High } else { Level::Low };
                                    a_s[i].set_level(state);
                                }
                                for i in 0..8 {
                                    let state = if d.c & (0x1 << i) > 0 { Level::High } else { Level::Low };
                                    c_s[i].set_level(state);
                                }
                            } else {
                                let bytes = d.as_bytes();
                                let e = uart_tx.write(&bytes).await;
                                if e.is_err() {
                                    // println!("tx err: {:?}", e)
                                }
                            }
                        }
                        None => {}
                    }
                }
            }
            _ => {}
        }
    }
}

async fn local_full_check(c_s: &mut [Output<'static>; 8], a_s: &mut [Output<'static>; 4]) {
    for row in 0..4 {
        for col in 0..8 {
            c_s[col].toggle();
            a_s[row].toggle();
            Timer::after_millis(50).await;
            c_s[col].toggle();
            a_s[row].toggle();
        }
    }
}
