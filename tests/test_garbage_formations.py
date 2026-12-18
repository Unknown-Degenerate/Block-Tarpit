"""Offline contracts for the supplied ten-column formation masks and docs."""
import pathlib
import re
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[1]
GARBAGE = (ROOT / "src/games/block_tarpit/garbage.rs").read_text()
GAME = (ROOT / "src/games/block_tarpit/mod.rs").read_text()

def masks():
    const=GARBAGE.split("pub const FORMATIONS:",1)[1].split("= [",1)[1].split("];",1)[0]
    return [re.findall(r"0b([01]+)",f)
            for f in re.findall(r"&\[([^\]]+)\]",const) if "0b" in f]

class FormationsTest(unittest.TestCase):
    def test_ten_distinct_valid_masks(self):
        rows = masks()
        self.assertIn("const WIDTH: usize = 10;", GAME)
        self.assertEqual(len(rows), 10)
        self.assertEqual(len({tuple(f) for f in rows}), 10)
        self.assertEqual([len(f) for f in rows],[2,3,3,4,3,4,3,3,3,8])
        for formation in rows:
            for row in formation:
                self.assertEqual(len(row), 10)
                self.assertIn("0", row)
                self.assertIn("1", row)

    def test_documentation_matches_all_masks(self):
        expected=["\n".join(r.translate(str.maketrans("01",".#")) for r in f)
                  for f in masks()]
        for filename in ("docs/GARBAGE-FORMATIONS.md","src/games/block_tarpit/README.md"):
            content=(ROOT/filename).read_text()
            self.assertEqual(re.findall(r"```text\n([.#\n]+?)\n```",content),expected)

    def test_receiver_selection_and_cadence_are_wired_into_game(self):
        self.assertIn("(1..=2).contains(&occupied)", GARBAGE)
        self.assertIn("last.filter(|&index| index < eligible)", GARBAGE)
        self.assertIn("if self.quads == 4", GARBAGE)
        self.assertIn("Attack { lines:3, patterns:0 }", GARBAGE)
        self.assertIn("if !self.versus { return Attack::default(); }", GAME)
        self.assertIn("self.attack_cycle.attack(cleared)", GAME)
        self.assertIn("let occupied=self.occupied_rows();", GAME)
        self.assertIn("garbage::select(occupied,self.last_formation,entropy)", GAME)
        self.assertIn("self.last_formation=Some(index);", GAME)
        self.assertIn("if changed { game.reset_attack_cycle(); }", GAME)
        self.assertIn("self.board.iter().filter", GAME)

if __name__ == "__main__":
    unittest.main()
