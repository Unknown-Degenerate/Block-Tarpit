# Quad-clear garbage formations

Ten columns; `#` is a garbage block, `.` is empty. Rows are shown in
final top-to-bottom order. These are the supplied ten-bit masks; the game
preserves their gaps exactly, including unsupported cells.

## Attack rules (cascade preview)

Each player has an independent counter of locks that clear four or more
rows during an active duel.
The first three qualifying locks send ordinary garbage; the fourth sends
one randomly selected special formation instead of the first three rows.
Extra cascade rows each add one ordinary garbage row. The cycle
then repeats. Solo clears do not count, and a new opponent resets the
partial cycle.

| Clear | Garbage sent |
| --- | --- |
| Single | None |
| Double | 1 ordinary row |
| Triple | 2 ordinary rows |
| First three qualifying locks | Total clear minus one ordinary rows |
| Every fourth qualifying lock | 1 special formation + ordinary rows beyond four |

Ordinary rows contain one randomly positioned hole. Each received special
formation excludes the last special layout received in that game, even
when ordinary garbage arrives in between.

## Vanish zone and delivery

The well stores 20 rows of 10 cells: 16 visible rows and four hidden rows
above the visible ceiling. Garbage shifts the entire settled board upward,
including hidden rows. Hidden blocks remain in storage and can reappear
when lower rows are cleared. Overflow past the top of the hidden buffer
ends the game.

Special formation selection uses the receiver's current settled board
after ordinary garbage has been applied. All 20 rows count toward
eligibility, including hidden rows; the falling piece does not count.

| Occupied settled rows | Eligible formations |
| ---: | --- |
| 0 | 1–9 |
| 1–2 | 1–10 |
| 3–20 | 1–9 |

The previous special formation is excluded from the eligible set. The
receiver recalculates eligibility before each incoming special formation.
Neither well displays its four hidden rows.

## 1. Formation 1

```text
#.#.#.#.#.
.#.#.#.#.#
```

## 2. Formation 2

```text
..#....#..
.#.####.#.
#...##...#
```

## 3. Formation 3

```text
....##....
..##..##..
##..##..##
```

## 4. Formation 4

```text
..######..
.##.##.##.
.########.
..#.##.#..
```

## 5. Formation 5

```text
###....###
#.#.##.#.#
###....###
```

## 6. Formation 6

```text
#........#
.########.
.########.
#.#.##.#.#
```

## 7. Formation 7

```text
..#....#..
.###..###.
##.####.##
```

## 8. Formation 8

```text
#........#
##..##..##
#.######.#
```

## 9. Formation 9

```text
.########.
.########.
#.#.#.#.#.
```

## 10. Formation 10

```text
#.........
#.........
#.........
#.........
#.........
#.........
#.........
.#.#.#.#.#
```

Formation 10 adds eight rows. It is eligible only when exactly one or two
of the receiver's 20 settled rows contain blocks at delivery time, and it
was not the previous special formation. It is not guaranteed to be selected.
