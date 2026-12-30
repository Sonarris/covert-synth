# `covert-synth` — Pure 64-Bit Integer 2-Adic Audio Synthesizer & `.c2a` Engine

## Architecture (C4 Model: `docs/architecture/workspace.dsl`)
- **`crates/core-2adic` (`#![no_std]`):** Zero-float `u64` wrapping phase accumulators (`PhaseOscillator64`), LSB-normalized exact `ActiveBits` oscillators, 64-bit signed integer State-Variable Filter (`IntegerSvf64`), and lossless `.c2a` (`C2A\x01`) bit-plane compression.
- **`crates/agent-mcp`:** Stdio JSON-RPC 2.0 server (`synthesize_2adic_c2a`, `decompose_key_octave`) rendering odd-key-aligned `.c2a` stems (`DecomposeKeyOctave(bytes).Key == Key`).

## Verification (`make test`)
Runs unit & end-to-end DFIR round-trip tests across Odd Keys `1, 3, 5, 7, 9` (`1024KiHz/64b`, `768KiHz/48b`, `640KiHz/40b`, `896KiHz/56b`, `576KiHz/36b`).
