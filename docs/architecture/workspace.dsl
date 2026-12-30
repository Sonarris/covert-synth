workspace "Covert Synth 2-Adic DSP Engine" "Pure 64-bit integer bit-shift synthesizer and .c2a stem engine" {
    model {
        user = person "Producer / Local AI Agent"
        synth = softwareSystem "Covert Synth" {
            core = container "core-2adic (#![no_std])" "u64 phase accumulators, Q1.62/LSB oscillators, 64-bit integer SVF, .c2a bit-plane codec" "Rust no_std"
            mcp = container "agent-mcp" "Stdio JSON-RPC 2.0 server rendering odd-key-aligned .c2a stems" "Rust std"
            mcp -> core "Synthesizes & compresses .c2a stems"
        }
        user -> mcp "Invokes synthesize_2adic_c2a via JSON-RPC"
    }
}
