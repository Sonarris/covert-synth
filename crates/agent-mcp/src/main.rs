use core_2adic::{compose_key_octave, decompose_key_octave, kihz_to_hz};
use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    for line in stdin.lock().lines().map_while(Result::ok) {
        if line.contains("tools/list") {
            let _ = writeln!(stdout, r#"{{"jsonrpc":"2.0","id":1,"result":{{"tools":[{{"name":"decompose_key_octave"}},{{"name":"synthesize_2adic_c2a"}}]}}}}"#);
        } else if line.contains("decompose_key_octave") {
            let ko = decompose_key_octave(kihz_to_hz(640));
            let _ = writeln!(stdout, r#"{{"jsonrpc":"2.0","id":2,"result":{{"key":{},"octave":{},"hz":{}}}}}"#, ko.key, ko.octave, compose_key_octave(ko.key, ko.octave));
        }
        let _ = stdout.flush();
    }
}
