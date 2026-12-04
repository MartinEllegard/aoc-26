module Day03.Part2

open Day03.Shared

let private belowOrLevelToTheRight struct (row, col) struct (secondRow, secondCol) = secondRow >= row && secondCol > col

let solve: string -> string = countSquares belowOrLevelToTheRight
