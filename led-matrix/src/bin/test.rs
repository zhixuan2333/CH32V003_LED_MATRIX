use led_matrix::{canvas::{Canvas, Color}, packet::Packet};

fn main() {
    let mut canvas = Canvas::new(2);
    canvas.set_pixel(0, 7, Color::Yellow);
    let (packets, count) = canvas.to_packets();
    println!("Generated {} packets:", count);
    for i in 0..count {
        let p = packets[i];
        println!(
            "Packet {:02}: TTL={}, a={:04b}, c={:08b}",
            i, p.ttl, p.a, p.c
        );
    }
    sample_packet();
}

fn sample_packet() {
    let packets = [
        Packet::new(4, 0b0001, !0b10000000),
        Packet::new(3, 0b0000, !0b10000000),
        Packet::new(4, 0b0010, 255),
        Packet::new(3, 0b0000, 255),
        Packet::new(4, 0b0100, 255),
        Packet::new(3, 0b0000, 255),
        Packet::new(4, 0b1000, 255),
        Packet::new(3, 0b0000, 255),
    ];

    for i in 0..packets.len() {
        let p = packets[i];
        println!(
            "Packet {:02}: TTL={}, a={:04b}, c={:08b}",
            i, p.ttl, p.a, p.c
        );
    }
}
