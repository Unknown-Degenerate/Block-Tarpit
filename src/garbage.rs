//! Original nine-column garbage formations. Each slice lists rows from
//! top to bottom. These are new patterns, not layouts from another game.
use crate::WIDTH;

pub const FULL_ROW: u16 = (1 << WIDTH) - 1;

pub const FORMATIONS: [&[u16]; 10] = [
    // Split wells
    &[0b110011011, 0b110101011, 0b111001111],
    // Staircase
    &[0b011111100, 0b101111110, 0b110111111],
    // Opposing shelves
    &[0b111100011, 0b110001111, 0b011111101],
    // Central channel
    &[0b111001111, 0b110011011, 0b111100111, 0b111011111],
    // Twin shafts
    &[0b101110101, 0b101110101, 0b101111101],
    // Broken ridge
    &[0b010101011, 0b111011101, 0b110110111, 0b111011111],
    // Offset steps
    &[0b001111111, 0b100111111, 0b111001111, 0b111011111],
    // Alternating notches
    &[0b111101011, 0b110111101, 0b111101011],
    // Wide valley
    &[0b110000011, 0b111000111, 0b111101111, 0b111101111],
    // Tall asymmetric ridge: sparse opponents only.
    &[0b110000000, 0b111000000, 0b110000011, 0b111000111,
      0b111001111, 0b111011111, 0b111011111],
];

/// Formation 10 is eligible only when exactly one or two settled rows
/// contain blocks. In every other case choose from the first nine.
pub fn select(occupied: usize, entropy: u64) -> usize {
    let eligible = if (1..=2).contains(&occupied) { 10 } else { 9 };
    (entropy % eligible) as usize
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Attack {
    pub lines: u32,
    pub patterns: u32,
}
impl Attack {
    pub fn is_empty(self) -> bool { self.lines == 0 && self.patterns == 0 }
    pub fn accumulate(&mut self, other: Self) {
        self.lines = self.lines.saturating_add(other.lines).min(32);
        self.patterns = self.patterns.saturating_add(other.patterns).min(4);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masks_are_nonempty_incomplete_and_fit_the_well() {
        for formation in FORMATIONS {
            assert!(!formation.is_empty());
            for &row in formation {
                assert!(row > 0 && row < FULL_ROW);
            }
        }
    }
    #[test]
    fn tenth_formation_only_eligible_with_one_or_two_occupied_rows() {
        for occupied in 0..=16 {
            let choices: Vec<_> = (0..90).map(|n| select(occupied,n)).collect();
            assert_eq!(choices.contains(&9), occupied == 1 || occupied == 2);
            for index in 0..9 { assert!(choices.contains(&index)); }
        }
    }
    #[test]
    fn independent_attack_queue_caps() {
        let mut a = Attack { lines: 31, patterns: 3 };
        a.accumulate(Attack { lines: 5, patterns: 5 });
        assert_eq!(a, Attack { lines: 32, patterns: 4 });
    }
}
