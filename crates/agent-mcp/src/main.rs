use core_2adic::c2a_container::{encode_c2a, C2aHeader};
use core_2adic::osc::PhaseOscillator64;
use core_2adic::{compose_key_octave, decompose_key_octave, kihz_to_hz};
use std::io::{self, BufRead, Read, Write};
use std::net::TcpListener;

fn parse_u64(s: &str, key: &str, def: u64) -> u64 {
    s.split(key).nth(1).and_then(|r| r.split(|c: char| !c.is_ascii_digit()).find(|t| !t.is_empty())).and_then(|n| n.parse().ok()).unwrap_or(def)
}

fn handle_rpc(line: &str) -> String {
    if line.contains("tools/list") {
        r#"{"jsonrpc":"2.0","id":1,"result":{"tools":[{"name":"decompose_key_octave"},{"name":"synthesize_2adic_c2a"}]}}"#.into()
    } else if line.contains("synthesize_2adic_c2a") {
        let (key, ro, bo, fo, frames) = (parse_u64(line, "\"key\"", 5), parse_u64(line, "\"rate_octave\"", 7) as u32, parse_u64(line, "\"bit_octave\"", 3) as u32, parse_u64(line, "\"freq_octave\"", 6) as u32, parse_u64(line, "\"frames\"", 1024));
        let path = line.split("\"out_path\"").nth(1).and_then(|r| r.split('"').nth(1)).unwrap_or("/data/stem.c2a");
        let mut osc = PhaseOscillator64::new_same_key(key, ro, bo, fo);
        let samples: Vec<i64> = (0..frames).map(|_| osc.next_triangle_exact()).collect();
        let bytes = encode_c2a(C2aHeader { key, rate_octave: ro as u8, bit_octave: bo as u8, channels: 1, frames }, &samples);
        let _ = std::fs::write(path, &bytes);
        format!(r#"{{"jsonrpc":"2.0","id":2,"result":{{"path":"{}","bytes":{},"hz":{},"bits":{}}}}}"#, path, bytes.len(), kihz_to_hz(compose_key_octave(key, ro)), compose_key_octave(key, bo))
    } else {
        let ko = decompose_key_octave(kihz_to_hz(parse_u64(line, "\"n\"", 640)));
        format!(r#"{{"jsonrpc":"2.0","id":3,"result":{{"key":{},"octave":{},"hz":{}}}}}"#, ko.key, ko.octave, ko.value)
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--serve") {
        let addr = args.get(2).map(String::as_str).unwrap_or("127.0.0.1:9092");
        let listener = TcpListener::bind(addr).expect("bind 127.0.0.1:9092");
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let body = if req.starts_with("GET /health") { r#"{"status":"ok","service":"covert-synth","version":"0.2.0"}"#.into() }
                else if req.starts_with("GET /openapi") { r#"{"openapi":"3.1.0","info":{"title":"Covert Synth 2-Adic API","version":"0.2.0"}}"#.into() }
                else { handle_rpc(req.split("\r\n\r\n").nth(1).unwrap_or("")) };
            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}", body.len(), body);
            let _ = stream.write_all(resp.as_bytes());
        }
        return;
    }
    let mut out = io::stdout();
    for line in io::stdin().lock().lines().map_while(Result::ok) { let _ = writeln!(out, "{}", handle_rpc(&line)); let _ = out.flush(); }
}
