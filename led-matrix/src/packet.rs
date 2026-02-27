#[derive(Clone, Copy, Debug)]
pub struct Packet {
    sof1: u8,
    sof2: u8,
    pub ttl: u8,
    pub a: u8,
    pub c: u8,
}

impl Packet {
    pub fn new(ttl: u8, a: u8, c: u8) -> Self {
        Packet {
            sof1: 0xAA,
            sof2: 0x55,
            ttl,
            a,
            c,
        }
    }

    // This function returns the packet as a byte array.
    // Automatically decrements the TTL value.
    pub fn as_bytes(&self) -> [u8; 5] {
        [self.sof1, self.sof2, self.ttl - 1, self.a, self.c]
    }

    pub fn from_bytes(data: [u8; size_of::<Self>()]) -> Self {
        Self::new(data[2], data[3], data[4])
    }
}

// Uart parser for Packet
enum ParseState {
    WaitSOF1,
    WaitSOF2,
    WaitTTL,
    WaitA,
    WaitB,
}

pub struct PacketParser {
    state: ParseState,
    data: [u8; size_of::<Packet>()],
}

impl PacketParser {
    pub fn new() -> Self {
        PacketParser {
            state: ParseState::WaitSOF1,
            data: [0u8; size_of::<Packet>()],
        }
    }
    pub fn parse(&mut self, data: u8) -> Option<Packet> {
        match self.state {
            ParseState::WaitSOF1 => {
                if data == 0xAA {
                    self.state = ParseState::WaitSOF2;
                    self.data[0] = 0xAA;
                }
                return None;
            }
            ParseState::WaitSOF2 => {
                if data == 0x55 {
                    self.state = ParseState::WaitTTL;
                    self.data[1] = 0xAA;
                }
                return None;
            }
            ParseState::WaitTTL => {
                self.state = ParseState::WaitA;
                self.data[2] = data;
                return None;
            }
            ParseState::WaitA => {
                self.state = ParseState::WaitB;
                self.data[3] = data;
                return None;
            }
            ParseState::WaitB => {
                self.state = ParseState::WaitSOF1;
                self.data[4] = data;
                return Some(Packet::from_bytes(self.data));
            }
        }
    }
}
