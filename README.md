# COVERT SYNTH :: PURE 64-BIT INTEGER 2-ADIC AUDIO SYNTHESIZER & `.c2a` ENGINE

**Covert Synth** is a deterministic, zero-floating-point, `#![no_std]`-compatible digital audio synthesizer and `.c2a` (`C2A\x01`) stem generator written in native **Rust**. Every oscillator phase accumulator, filter coefficient, word-length mask, and lossless compression block operates strictly via hardware bit-shifts (`<<`, `>>`) on irreducible **Odd Keys** ($1, 3, 5, 7, 9, \dots$) and **Binary Octaves** ($\text{Key} \ll \text{Octave}$).

---

## 01. C4 & STRUCTURIZR SYSTEM TOPOLOGY (`docs/architecture/workspace.dsl`)

| Crate / Module | Target | Architectural Responsibility |
| :--- | :--- | :--- |
| **`crates/core-2adic`** | `#![no_std]` + `alloc` | Zero-heap-allocation 2-adic DSP kernel (`lib.rs`, `osc.rs`, `svf.rs`, `c2a_container.rs`) |
| **`crates/agent-mcp`** | `std` Binary | Stdio JSON-RPC 2.0 MCP server exposing `synthesize_2adic_c2a` and `decompose_key_octave` |

---

## 02. IMPLEMENTED DSP & CONTAINER MODULES

- **2-Adic Key/Octave Decomposition (`src/lib.rs`):** `decompose_key_octave`, `compose_key_octave`, `kihz_to_hz` ($\text{KiHz} \ll 10$), and two's-complement wrapping 2nd-order linear prediction (`compress_2adic_block`).
- **64-Bit Wrapping Phase Oscillators (`src/osc.rs`):** `PhaseOscillator64` with zero-drift `u64` wrapping phase accumulation (`step = ((freq_hz << 64) / rate_hz)`) and LSB-normalized `next_triangle_exact()` bit-depth masking (`shift_mask = 64 - bits`) across full-scale `64-bit` (Key 1), `48-bit` (Key 3), `40-bit` (Key 5), `56-bit` (Key 7), and `36-bit` (Key 9).
- **64-Bit Integer State-Variable Filter (`src/svf.rs`):** `IntegerSvf64` 2-pole lowpass filter using pure saturating integer arithmetic and bit-shift cutoff/damping (`>> cutoff_shift`, `>> damp_shift`).
- **`.c2a` (`C2A\x01`) Lossless Codec (`src/c2a_container.rs`):** 64-byte fixed binary header, shared trailing-zero `CommonShift` extraction, tight $W$-bit plane packing, and automatic Odd-Key file-size alignment (`decompose_key_octave(len).key == header.key`).

---

## 03. VERIFICATION & BUILD (`Makefile`)

```sh
# Execute unit & 10-case Stereo/Mono Odd-Key 1..9 DFIR round-trip suite
make test
```

- **Reference Specs:** [docs/DSP_AND_C2A_ARCHITECTURE.md](docs/DSP_AND_C2A_ARCHITECTURE.md) · [docs/architecture/workspace.dsl](docs/architecture/workspace.dsl)

## Documentation Table of Contents (`docs/`)
- [docs/README.md](docs/README.md) — Central Documentation Index
- [docs/DSP_AND_C2A_ARCHITECTURE.md](docs/DSP_AND_C2A_ARCHITECTURE.md) — Pure 64-Bit Integer 2-Adic DSP & `.c2a` Codec Specification
- [docs/architecture/README.md](docs/architecture/README.md) — C4 / Structurizr Model ([workspace.dsl](docs/architecture/workspace.dsl))
- [docs/dfir-reports/README.md](docs/dfir-reports/README.md) — DFIR Audit Reports ([LATEST_RESULTS.md](docs/dfir-reports/LATEST_RESULTS.md))
