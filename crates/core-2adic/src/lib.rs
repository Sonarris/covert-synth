#![no_std]
extern crate alloc;
pub mod c2a_container;
pub mod osc;
pub mod svf;

use alloc::vec::Vec;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyOctave { pub key: u64, pub octave: u32, pub value: u64 }

#[inline]
pub const fn decompose_key_octave(n: u64) -> KeyOctave {
    if n == 0 { return KeyOctave { key: 0, octave: 0, value: 0 }; }
    let octave = n.trailing_zeros();
    let key = n >> octave;
    KeyOctave { key, octave, value: key << octave }
}

#[inline]
pub const fn compose_key_octave(key: u64, octave: u32) -> u64 { key << octave }

#[inline]
pub const fn kihz_to_hz(kihz: u64) -> u64 { kihz << 10 }

pub fn compress_2adic_block(samples: &[i64]) -> (u8, u8, Vec<u8>) {
    let mut zz = Vec::with_capacity(samples.len());
    let mut or_all = 0u64;
    for (i, &x) in samples.iter().enumerate() {
        let d = match i { 0 => x, 1 => x.wrapping_sub(samples[0]), _ => x.wrapping_sub(samples[i - 1].wrapping_shl(1).wrapping_sub(samples[i - 2])) };
        let u = ((d << 1) ^ (d >> 63)) as u64;
        zz.push(u);
        or_all |= u;
    }
    if or_all == 0 { return (0, 0, Vec::new()); }
    let shift = or_all.trailing_zeros() as u8;
    let mut max_r = 0u64;
    for u in &mut zz { *u >>= shift; if *u > max_r { max_r = *u; } }
    let w = (64 - max_r.leading_zeros()) as u8;
    let mut out = alloc::vec![0u8; (((zz.len() as u64) * (w as u64) + 7) >> 3) as usize];
    let mut bit_pos = 0u64;
    for r in zz {
        for b in 0..w {
            if ((r >> b) & 1) != 0 { out[(bit_pos >> 3) as usize] |= 1 << (bit_pos & 7); }
            bit_pos += 1;
        }
    }
    (shift, w, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify_c2a_roundtrip() {
        use c2a_container::{decode_c2a, encode_c2a, C2aHeader};
        use osc::PhaseOscillator64;
        for &(k, ro, bo, fo) in &[(1,10,6,9),(3,8,4,7),(5,7,3,6),(7,7,3,6),(9,6,2,5)] { let mut osc = PhaseOscillator64::new_same_key(k, ro, bo, fo);
        let s: Vec<i64> = (0..512).map(|_| osc.next_triangle_exact()).collect();
        let h = C2aHeader { key: k, rate_octave: ro as u8, bit_octave: bo as u8, channels: 1, frames: 512 }; let enc = encode_c2a(h, &s); assert_eq!(decompose_key_octave(enc.len() as u64).key, k);
        assert_eq!((h, s.clone()), decode_c2a(&enc).unwrap()); }
    }
}

#[test]
fn verify_integer_svf_and_stereo_keys() {
    use c2a_container::{decode_c2a, encode_c2a, C2aHeader};
    use osc::PhaseOscillator64;
    use svf::IntegerSvf64;
    let mut osc_l = PhaseOscillator64::new_same_key(3, 8, 4, 7); // Key 3: 768 KiHz / 48-bit
    let mut osc_r = PhaseOscillator64::new_same_key(3, 8, 4, 8);
    let mut svf_l = IntegerSvf64::new(3, 2);
    let mut svf_r = IntegerSvf64::new(3, 2);
    let mut interleaved = alloc::vec::Vec::with_capacity(512);
    for _ in 0..256 {
        interleaved.push(svf_l.process_lp(osc_l.next_triangle_exact()));
        interleaved.push(svf_r.process_lp(osc_r.next_triangle_exact()));
    }
    let hdr = C2aHeader { key: 3, rate_octave: 8, bit_octave: 4, channels: 2, frames: 256 };
    let enc = encode_c2a(hdr, &interleaved);
    assert_eq!(decompose_key_octave(enc.len() as u64).key, 3);
    assert_eq!((hdr, interleaved), decode_c2a(&enc).unwrap());
}
