/// Pure 64-bit signed integer State-Variable Filter (zero float, #![no_std]).
/// Cutoff `cutoff_shift` (1..12) and resonance `damp_shift` (1..8) operate purely via bit-shifts.
#[derive(Debug, Clone, Copy, Default)]
pub struct IntegerSvf64 {
    pub ic1eq: i64,
    pub ic2eq: i64,
    pub cutoff_shift: u32,
    pub damp_shift: u32,
}

impl IntegerSvf64 {
    pub const fn new(cutoff_shift: u32, damp_shift: u32) -> Self {
        Self { ic1eq: 0, ic2eq: 0, cutoff_shift, damp_shift }
    }

    #[inline]
    pub fn process_lp(&mut self, input: i64) -> i64 {
        let v3 = input.saturating_sub(self.ic2eq);
        let damped = self.ic1eq >> self.damp_shift;
        let v1 = self.ic1eq.saturating_add((v3.saturating_sub(damped)) >> self.cutoff_shift);
        let v2 = self.ic2eq.saturating_add(v1 >> self.cutoff_shift);
        self.ic1eq = (v1 << 1).saturating_sub(self.ic1eq);
        self.ic2eq = (v2 << 1).saturating_sub(self.ic2eq);
        v2
    }
}
