//! Original nine-column garbage formations. Each slice lists rows from
//! top to bottom. These are new patterns, not layouts from another game.
use super::WIDTH;

pub const FULL_ROW: u16 = (1 << WIDTH) - 1;

pub const FORMATIONS: [&[u16]; 10] = [
    // Scattered islands.
    &[0b010001000, 0b011011010],
    // Broken stair.
    &[0b100000000, 0b110000100, 0b111001100],
    // Offset mesas.
    &[0b000000100, 0b000110100, 0b001110110],
    // Forked escarpment.
    &[0b001000000, 0b011000000, 0b011100010, 0b111101011],
    // Double steps.
    &[0b010000000, 0b011000000, 0b011101000, 0b011101101],
    // Central spire.
    &[0b000010000, 0b000110000, 0b001110010, 0b101111010],
    // Hill and island.
    &[0b010000000, 0b111000010, 0b111100110],
    // Offset pocket.
    &[0b000001000, 0b011001100, 0b011011101],
    // Zigzag shore.
    &[0b000101001, 0b101101101],
    // Stepped tower — sparse opponents only.
    &[0b000000010, 0b000000010, 0b000000011, 0b000000111, 0b000000111, 0b000100111, 0b101110111],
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
            let blocks: u32 = formation.iter().map(|row| row.count_ones()).sum();
            assert!(blocks as usize * 5 <= formation.len() * WIDTH * 3);
            for pair in formation.windows(2) {
                assert_eq!(pair[0] & !pair[1], 0, "unsupported upper cell");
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
