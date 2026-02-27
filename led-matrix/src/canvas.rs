use crate::packet;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Off = 0,
    Red = 1,
    Green = 2,
    Yellow = 3,
}

pub struct Canvas {
    node_count: u8,          // 1-4
    width: u8,               // 8*x
    height: u8,              // fixed to 8
    image: [[Color; 8]; 32], // [x][y], max 8*32
}

impl Canvas {
    pub fn new(node_count: u8) -> Self {
        if node_count == 0 || node_count > 4 {
            panic!("node_count must be between 1 and 4");
        }
        Canvas {
            node_count,
            width: node_count * 8,
            height: 8,
            image: [[Color::Off; 8]; 32],
        }
    }

    pub fn clear(&mut self) {
        self.image = [[Color::Off; 8]; 32];
    }

    /// Convert canvas to packets for transmission.
    /// Each node uses TTL = (node_count - node_index) as base.
    /// TTL * 2 controls columns 0-3, TTL * 2 - 1 controls columns 4-7.
    /// Bits 0-3 = green, bits 4-7 = red. Yellow = both.
    /// Returns (packets array, count of valid packets).
    pub fn to_packets(&self) -> ([packet::Packet; 32], usize) {
        // Max: 4 nodes × 8 rows × 2 packets = 64 packets
        let mut packets = [packet::Packet::new(0, 0, 0); 32];
        let mut idx = 0;

        for node in 0..self.node_count {
            // node 0 (leftmost) has base TTL = node_count
            // node 1 has base TTL = node_count - 1, etc.
            let base_ttl = self.node_count - node;

            // TTL * 2 controls columns 0..4, TTL * 2 - 1 controls columns 4..8
            let ttl_first_half = base_ttl * 2;
            let ttl_second_half = base_ttl * 2 - 1;

            let x_offset = (node * 8) as usize;

            // For each row (y coordinate, 0 at top)
            for x in 0..8u8 {
                let mut nred_bits: u8 = 0;
                let mut ngreen_bits: u8 = 0;
                for y in 0..8u8 {
                    match self.image[x_offset + x as usize][y as usize] {
                        Color::Red => nred_bits |= 1 << y,
                        Color::Green => ngreen_bits |= 1 << y,
                        Color::Yellow => {
                            nred_bits |= 1 << y;
                            ngreen_bits |= 1 << y;
                        }
                        Color::Off => {}
                    }
                }

                let a = if x >= 4 { 0 } else { 1u8 << x };
                packets[idx] = packet::Packet::new(ttl_first_half, a, !ngreen_bits);
                idx += 1;
                let a = if x < 4 { 0 } else { 1u8 << (x - 4) };
                packets[idx] = packet::Packet::new(ttl_second_half, a, !nred_bits);
                idx += 1;
            }
            // for y in 0..8u8 {
            //     let mut nred_bits: u8 = 0;
            //     let mut ngreen_bits: u8 = 0;
            //     for x in 0..8u8 {
            //         match self.image[y as usize][x_offset + x as usize] {
            //             Color::Red => nred_bits |= 1 << x,
            //             Color::Green => ngreen_bits |= 1 << x,
            //             Color::Yellow => {
            //                 nred_bits |= 1 << x;
            //                 ngreen_bits |= 1 << x;
            //             }
            //             Color::Off => {}
            //         }
            //     }
            // }
            // // First half: row 0-3, bits 0-3 green, bits 4-7 red
            // let mut first_half_bits: u8 = 0;
            // // Second half: columns 4-7, bits 0-3 green, bits 4-7 red
            // let mut second_half_bits: u8 = 0;

            // for col in 0..4u8 {
            //     let x = x_offset + col as usize;
            //     let color = self.image[row as usize][x];

            //     if matches!(color, Color::Green | Color::Yellow) {
            //         first_half_bits |= 1 << col;
            //     }
            //     if matches!(color, Color::Red | Color::Yellow) {
            //         first_half_bits |= 1 << (col + 4);
            //     }
            // }

            // for col in 4..8u8 {
            //     let x = x_offset + col as usize;
            //     let bit_pos = col - 4;
            //     let color = self.image[row as usize][x];

            //     if matches!(color, Color::Green | Color::Yellow) {
            //         second_half_bits |= 1 << bit_pos;
            //     }
            //     if matches!(color, Color::Red | Color::Yellow) {
            //         second_half_bits |= 1 << (bit_pos + 4);
            //     }
            // }

            // packets[idx] = packet::Packet::new(ttl_first_half, first_half_bits, row);
            // idx += 1;
            // packets[idx] = packet::Packet::new(ttl_second_half, second_half_bits, row);
            // idx += 1;
        }

        (packets, idx)
    }

    pub fn set_pixel(&mut self, x: u8, y: u8, color: Color) {
        if x < self.width && y < self.height {
            self.image[x as usize][y as usize] = color;
        }
    }
}
