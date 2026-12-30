use alloc::vec::Vec;
use crate::{compose_key_octave, compress_2adic_block, decompose_key_octave, kihz_to_hz};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct C2aHeader { pub key: u64, pub rate_octave: u8, pub bit_octave: u8, pub channels: u8, pub frames: u64 }

pub fn decompress_2adic_block(shift: u8, w: u8, packed: &[u8], count: usize) -> Vec<i64> {
    let mut deltas = alloc::vec![0i64; count];
    if w > 0 {
        let mut bit_pos = 0u64;
        for d in deltas.iter_mut() {
            let mut r = 0u64;
            for b in 0..w {
                if ((packed[(bit_pos >> 3) as usize] >> (bit_pos & 7)) & 1) != 0 { r |= 1 << b; }
                bit_pos += 1;
            }
            let u = r << shift;
            *d = ((u >> 1) as i64) ^ -((u & 1) as i64);
        }
    }
    let mut out = Vec::with_capacity(count);
    for (i, &d) in deltas.iter().enumerate() {
        out.push(match i { 0 => d, 1 => d.wrapping_add(out[0]), _ => d.wrapping_add(out[i - 1].wrapping_shl(1).wrapping_sub(out[i - 2])) });
    }
    out
}

pub fn encode_c2a(hdr: C2aHeader, samples: &[i64]) -> Vec<u8> {
    let rate_ki = compose_key_octave(hdr.key, hdr.rate_octave as u32);
    let bits = compose_key_octave(hdr.key, hdr.bit_octave as u32);
    let mut buf = alloc::vec![0u8; 64];
    buf[0..4].copy_from_slice(b"C2A\x01");
    buf[4..12].copy_from_slice(&hdr.key.to_le_bytes());
    buf[12] = hdr.rate_octave; buf[13] = hdr.bit_octave; buf[14] = hdr.channels;
    buf[16..24].copy_from_slice(&hdr.frames.to_le_bytes());
    buf[24..32].copy_from_slice(&kihz_to_hz(rate_ki).to_le_bytes());
    buf[32..40].copy_from_slice(&bits.to_le_bytes());
    let (shift, w, payload) = compress_2adic_block(samples);
    buf[15] = shift; buf[40] = w;
    buf[44..48].copy_from_slice(&(payload.len() as u32).to_le_bytes());
    buf.extend_from_slice(&payload);
    while hdr.key > 0 && (hdr.key & 1) == 1 && decompose_key_octave(buf.len() as u64).key != hdr.key {
        buf.push(0);
    }
    buf
}

pub fn decode_c2a(bytes: &[u8]) -> Option<(C2aHeader, Vec<i64>)> {
    if bytes.len() < 64 || &bytes[0..4] != b"C2A\x01" { return None; }
    let hdr = C2aHeader {
        key: u64::from_le_bytes(bytes[4..12].try_into().ok()?),
        rate_octave: bytes[12], bit_octave: bytes[13], channels: bytes[14],
        frames: u64::from_le_bytes(bytes[16..24].try_into().ok()?),
    };
    let plen = u32::from_le_bytes(bytes[44..48].try_into().ok()?) as usize;
    if bytes.len() < 64 + plen { return None; }
    Some((hdr, decompress_2adic_block(bytes[15], bytes[40], &bytes[64..64 + plen], (hdr.frames as usize) * (hdr.channels as usize))))
}
