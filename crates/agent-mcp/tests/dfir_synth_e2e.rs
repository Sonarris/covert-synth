use core_2adic::c2a_container::{decode_c2a, encode_c2a, C2aHeader};
use core_2adic::decompose_key_octave;
use core_2adic::osc::PhaseOscillator64;
use core_2adic::svf::IntegerSvf64;

#[test]
fn dfir_e2e_all_odd_keys_stereo_and_mono_c2a_custody() {
    for &(key, ro, bo, fo) in &[(1, 10, 6, 9), (3, 8, 4, 7), (5, 7, 3, 6), (7, 7, 3, 6), (9, 6, 2, 5)] {
        for ch in [1u8, 2u8] {
            let mut osc = PhaseOscillator64::new_same_key(key, ro, bo, fo);
            let mut svf = IntegerSvf64::new(3, 2);
            let count = 256 * (ch as usize);
            let samples: Vec<i64> = (0..count).map(|_| svf.process_lp(osc.next_triangle_exact())).collect();
            let hdr = C2aHeader { key, rate_octave: ro as u8, bit_octave: bo as u8, channels: ch, frames: 256 };
            let encoded = encode_c2a(hdr, &samples);
            assert_eq!(decompose_key_octave(encoded.len() as u64).key, key);
            assert_eq!((hdr, samples), decode_c2a(&encoded).unwrap());
        }
    }
}
