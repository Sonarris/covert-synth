use core_2adic::c2a_container::{encode_c2a, C2aHeader};
use core_2adic::osc::PhaseOscillator64;
use core_2adic::{compose_key_octave, decompose_key_octave, kihz_to_hz};
use std::io::{self, BufRead, Write};

fn parse_u64(s: &str, key: &str, def: u64) -> u64 {
    s.split(key).nth(1)
        .and_then(|r| r.split(|c: char| !c.is_ascii_digit()).find(|t| !t.is_empty()))
        .and_then(|n| n.parse().ok()).unwrap_or(def)
}

fn parse_str<'a>(s: &'a str, key: &str, def: &'a str) -> &'a str {
    s.split(key).nth(1).and_then(|r| r.split('"').nth(1)).unwrap_or(def)
}

fn main() {
    let mut out = io::stdout();
    for line in io::stdin().lock().lines().map_while(Result::ok) {
        if line.contains("tools/list") {
            let _ = writeln!(out, r#"{{"jsonrpc":"2.0","id":1,"result":{{"tools":[{{"name":"decompose_key_octave"}},{{"name":"synthesize_2adic_c2a"}}]}}}}"#);
        } else if line.contains("synthesize_2adic_c2a") {
            let key = parse_u64(&line, "\"key\"", 5);
            let rate_oct = parse_u64(&line, "\"rate_octave\"", 7) as u32;
            let bit_oct = parse_u64(&line, "\"bit_octave\"", 3) as u32;
            let freq_oct = parse_u64(&line, "\"freq_octave\"", 6) as u32;
            let frames = parse_u64(&line, "\"frames\"", 1024);
            let path = parse_str(&line, "\"out_path\"", "/tmp/stem_key5.c2a");
            let mut osc = PhaseOscillator64::new_same_key(key, rate_oct, bit_oct, freq_oct);
            let samples: Vec<i64> = (0..frames).map(|_| osc.next_triangle_exact()).collect();
            let hdr = C2aHeader { key, rate_octave: rate_oct as u8, bit_octave: bit_oct as u8, channels: 1, frames };
            let c2a_bytes = encode_c2a(hdr, &samples);
            let _ = std::fs::write(path, &c2a_bytes);
            let _ = writeln!(out, r#"{{"jsonrpc":"2.0","id":2,"result":{{"path":"{}","bytes":{},"hz":{},"bits":{}}}}}"#, path, c2a_bytes.len(), kihz_to_hz(compose_key_octave(key, rate_oct)), compose_key_octave(key, bit_oct));
        } else if line.contains("decompose_key_octave") {
            let n = parse_u64(&line, "\"n\"", 640);
            let ko = decompose_key_octave(kihz_to_hz(n));
            let _ = writeln!(out, r#"{{"jsonrpc":"2.0","id":3,"result":{{"key":{},"octave":{},"hz":{}}}}}"#, ko.key, ko.octave, ko.value);
        }
        let _ = out.flush();
    }
}
