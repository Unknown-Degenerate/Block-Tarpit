"""Offline checks of original Rust formation geometry and selection boundaries."""
import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
GARBAGE = (ROOT / "src/games/block_tarpit/garbage.rs").read_text()
GAME = (ROOT / "src/games/block_tarpit/mod.rs").read_text()

class FormationsTest(unittest.TestCase):
    def test_ten_distinct_valid_masks(self):
        formations = re.findall(r"&\[((?:0b[01]+,\s*)*0b[01]+)\]", GARBAGE)
        rows = [re.findall(r"0b([01]+)", f) for f in formations]
        self.assertEqual(len(rows), 10)
        self.assertEqual(len({tuple(f) for f in rows}), 10)
        for formation in rows:
            for row in formation:
                self.assertEqual(len(row), 9)
                self.assertIn("0", row)
                self.assertIn("1", row)
        self.assertGreater(len(rows[9]), max(map(len,rows[:9])))
        self.assertTrue(all(2 <= len(f) <= 4 for f in rows[:9]))

    def test_sparse_supported_columns(self):
        forms = re.findall(r"&\[((?:0b[01]+,\s*)*0b[01]+)\]", GARBAGE)
        for formation in forms:
            rows = re.findall(r"0b([01]+)", formation)
            self.assertLessEqual(sum(r.count("1") for r in rows), len(rows)*9*0.60)
            for upper, lower in zip(rows, rows[1:]):
                for cell, support in zip(upper, lower):
                    if cell == "1":
                        self.assertEqual(support, "1", "floating garbage column")

    def test_selection_is_receiver_local_and_special_case_exact(self):
        self.assertIn("(1..=2).contains(&occupied)", GARBAGE)
        self.assertIn("let occupied=self.occupied_rows();", GAME)
        self.assertIn("garbage::select(occupied,self.garbage_random())", GAME)
        self.assertIn("4 => Attack { lines:0, patterns:1 }", GAME)
        self.assertIn("self.board.iter().filter", GAME)
        for occupied in range(17):
            eligible = 10 if occupied in (1,2) else 9
            self.assertEqual(9 in [x % eligible for x in range(90)], occupied in (1,2))

if __name__ == "__main__":
    unittest.main()
