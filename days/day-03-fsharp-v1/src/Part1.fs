module Day03.Part1

open Day03.Shared

let private sameRowToTheRight struct (row, col) struct (secondRow, secondCol) = secondRow = row && secondCol > col

// Named `solve` rather than `process`: `process` is reserved for future use
// in F# and triggers warning FS0046.
let solve: string -> string = countSquares sameRowToTheRight
