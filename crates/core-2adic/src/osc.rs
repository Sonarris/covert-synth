use crate::{compose_key_octave, kihz_to_hz};

#[derive(Debug, Clone, Copy)]
pub struct PhaseOscillator64 { pub phase: u64, pub step: u64, pub shift_mask: u32 }

impl PhaseOscillator64 {
    pub const fn new_same_key(key: u64, rate_oct: u32, bit_oct: u32, freq_oct: u32) -> Self {
        let rate_hz = kihz_to_hz(compose_key_octave(key, rate_oct)) as u128;
        let freq_hz = compose_key_octave(key, freq_oct) as u128;
        let bits = compose_key_octave(key, bit_oct) as u32;
        Self { phase: 0, step: ((freq_hz << 64) / rate_hz) as u64, shift_mask: 64 - bits }
    }
    #[inline]
    pub fn next_triangle_exact(&mut self) -> i64 {
        let s = (self.phase as i64) >> 1;
        let tri = if s < 0 { !s } else { s } - (1i64 << 61);
        self.phase = self.phase.wrapping_add(self.step);
        (tri << 1) >> self.shift_mask // True LSB-aligned N-bit signed integer
    }
}
