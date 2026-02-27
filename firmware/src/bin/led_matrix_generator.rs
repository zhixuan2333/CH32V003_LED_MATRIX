#![no_std]
#![no_main]
#![feature(type_alias_impl_trait)]
#![feature(impl_trait_in_assoc_type)]

use ch32_hal::delay::{self, Delay};
use ch32_hal::usart::{self, Uart};
use ch32_hal::{bind_interrupts, peripherals};
use embassy_executor::Spawner;
use embassy_time::Timer;
use led_matrix::canvas::{Canvas, Color};
use led_matrix::packet::Packet;
use {ch32_hal as hal, panic_halt as _};

bind_interrupts!(pub struct Irqs {
    USART1 => usart::InterruptHandler<peripherals::USART1>;
});

#[qingke_rt::entry]
fn main() -> ! {
    let mut config = hal::Config::default();
    config.rcc = hal::rcc::Config::SYSCLK_FREQ_48MHZ_HSI;
    let p = hal::init(config);
    let mut config: usart::Config = Default::default();
    config.baudrate = 115200;

    let uart = Uart::new_blocking(p.USART1, p.PD6, p.PD5, config).unwrap();

    let (mut uart_tx, _uart_rx) = uart.split();
    let mut canvas = Canvas::new(2);
    canvas.set_pixel(0, 7, Color::Yellow);
    let (packets, _count) = canvas.to_packets();
    loop {

    for i in 0.._count {
        uart_tx.blocking_write(&packets[i].as_bytes());
        // Delay.delay_us(1);
        Delay.delay_ms(500);

    }

        
    }
    // let packets = [
    //     Packet::new(1, 0b1111, 0b00010001).as_bytes(),
    //     Packet::new(1, 0b0000, 0b11111111).as_bytes(),
    //     Packet::new(2, 0b1111, 0b00100010).as_bytes(),
    //     Packet::new(2, 0b0000, 0b11111111).as_bytes(),
    //     Packet::new(3, 0b1111, 0b01000100).as_bytes(),
    //     Packet::new(3, 0b0000, 0b11111111).as_bytes(),
    //     Packet::new(4, 0b1111, 0b10001000).as_bytes(),
    //     Packet::new(4, 0b0000, 0b11111111).as_bytes(),
    // ];

    // let packets = [
    //     Packet::new(4, 0b0001, !0b10000000).as_bytes(),
    //     Packet::new(3, 0b0000, !0b10000000).as_bytes(),
    //     Packet::new(3, 0b0000, !0b00000000).as_bytes(),
    //     Packet::new(4, 0b0010, 255).as_bytes(),
    //     Packet::new(3, 0b0000, 255).as_bytes(),
    //     Packet::new(4, 0b0100, 255).as_bytes(),
    //     Packet::new(3, 0b0000, 255).as_bytes(),
    //     Packet::new(4, 0b1000, 255).as_bytes(),
    //     Packet::new(3, 0b0000, 255).as_bytes(),
    // ];

    // loop {
    //     for packet in packets {
    //         uart_tx.blocking_write(&packet);
    //         Delay.delay_ms(30); // Adjust the delay as needed
    //     }
    // }
}
