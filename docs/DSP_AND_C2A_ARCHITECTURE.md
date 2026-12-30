# `covert-synth` :: Pure 64-Bit Integer 2-Adic DSP & `.c2a` Architecture

## 1. Zero-Float `#![no_std]` DSP Kernel (`crates/core-2adic`)
- **2-Adic Odd-Key Math (`src/lib.rs`):** Decomposes any integer $n > 0$ into $(\text{Key}, \text{Octave})$ via `n.trailing_zeros()` and bit-shifts ($\text{KiHz} \ll 10 = \text{Hz}$), enforcing exact same-key coherence across sample rate, active word depth, and oscillator pitch.
- **64-Bit Wrapping Phase Oscillators (`src/osc.rs`):** `PhaseOscillator64` computes `step = ((freq_hz << 64) / rate_hz)` once at initialization and advances via single-cycle `u64::wrapping_add` with zero phase drift, masking outputs to exact LSB-aligned `ActiveBits` (`shift_mask = 64 - bits`).
- **64-Bit Signed Integer SVF (`src/svf.rs`):** `IntegerSvf64` implements a 2-pole Chamberlin/ZDF-inspired integer state-variable lowpass filter using saturating integer ops and bit-shift coefficients (`>> cutoff_shift`, `>> damp_shift`).
- **Lossless `.c2a` Codec (`src/c2a_container.rs`):** Encodes 64-byte `C2A\x01` headers, 2nd-order two's-complement wrapping deltas, shared trailing-zero `CommonShift` extraction, $W$-bit plane packing, and Odd-Key file-size alignment (`decompose_key_octave(len).key == header.key`).

## 2. Local AI Agent Interface (`crates/agent-mcp`)
- Stdio JSON-RPC 2.0 server (`tools/list`, `decompose_key_octave`, `synthesize_2adic_c2a`) rendering odd-key-aligned mono/stereo `.c2a` stems directly to disk.
