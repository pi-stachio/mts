

pub struct BitWriter {
    buf: Vec<u8>,
    cur: u8,
    n_bits: u8, 
}

impl BitWriter {
    pub fn new() -> Self {
        Self { buf: Vec::new(), cur: 0, n_bits: 0 }
    }

    pub fn write_bit(&mut self, bit: u8) {
        self.cur = (self.cur << 1) | (bit & 1);
        self.n_bits += 1;
        if self.n_bits == 8 {
            self.buf.push(self.cur);
            self.cur = 0;
            self.n_bits = 0;
        }
    }

    pub fn write_bits(&mut self, value: u32, count: u8) {
        for i in (0..count).rev() {
            self.write_bit(((value >> i) & 1) as u8);
        }
    }

    
    pub fn finish(mut self) -> Vec<u8> {
        if self.n_bits > 0 {
            self.cur <<= 8 - self.n_bits;
            self.buf.push(self.cur);
        }
        self.buf
    }
}

impl Default for BitWriter {
    fn default() -> Self {
        Self::new()
    }
}

pub struct BitReader<'a> {
    data: &'a [u8],
    byte_pos: usize,
    bit_pos: u8,
}

impl<'a> BitReader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, byte_pos: 0, bit_pos: 0 }
    }

   
    pub fn read_bit(&mut self) -> Option<u8> {
        if self.byte_pos >= self.data.len() {
            return None;
        }
        let byte = self.data[self.byte_pos];
        let bit = (byte >> (7 - self.bit_pos)) & 1;
        self.bit_pos += 1;
        if self.bit_pos == 8 {
            self.bit_pos = 0;
            self.byte_pos += 1;
        }
        Some(bit)
    }

    #[cfg(test)]
    pub fn read_bits(&mut self, count: u8) -> Option<u32> {
        let mut value = 0u32;
        for _ in 0..count {
            value = (value << 1) | self.read_bit()? as u32;
        }
        Some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_bits() {
        let mut w = BitWriter::new();
        w.write_bits(0b101, 3);
        w.write_bits(0b11001100, 8);
        w.write_bit(1);
        let bytes = w.finish();

        let mut r = BitReader::new(&bytes);
        assert_eq!(r.read_bits(3), Some(0b101));
        assert_eq!(r.read_bits(8), Some(0b11001100));
        assert_eq!(r.read_bit(), Some(1));
    }

    #[test]
    fn read_past_end_returns_none() {
        let bytes = [0u8; 1];
        let mut r = BitReader::new(&bytes);
        r.read_bits(8).unwrap();
        assert_eq!(r.read_bit(), None);
    }
}