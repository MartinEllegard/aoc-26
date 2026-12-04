module Day03.Shared

open System
open System.Collections.Generic

type Tree = (struct (int * int))

let parseTrees (input: string) : Tree list =
    [ for row, line in input.Split('\n', StringSplitOptions.RemoveEmptyEntries) |> Seq.indexed do
          for col, cell in Seq.indexed line do
              if cell = '#' then
                  struct (row, col) ]

let countSquares (isSecondCorner: Tree -> Tree -> bool) (input: string) : string =
    let trees = parseTrees input
    let treeSet = HashSet trees
    let isTree (tree: Tree) = treeSet.Contains tree

    let completesSquare struct (row, col) struct (secondRow, secondCol) =
        let down, right = secondRow - row, secondCol - col

        isTree struct (row + right, col - down)
        && isTree struct (row + right + down, col - down + right)

    trees
    |> List.sumBy (fun first ->
        trees
        |> List.filter (fun second -> isSecondCorner first second && completesSquare first second)
        |> List.length)
    |> string
