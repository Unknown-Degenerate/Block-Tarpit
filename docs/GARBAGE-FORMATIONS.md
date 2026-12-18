# Quad-clear garbage formations

Ten columns; `#` is a garbage block, `.` is empty. Rows are shown in
final top-to-bottom order. These are the supplied ten-bit masks; the game
preserves their gaps exactly, including unsupported cells.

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

Formation 10 adds eight rows and is eligible only when the receiver has
exactly one or two occupied settled rows at delivery time. The most recently
received special formation is always excluded from the next special selection.
