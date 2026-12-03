module Day02.Part1

[<Literal>]
let ColorCount = 6

let inline colorIndex (c: char) : int =
    match c with
    | 'r' -> 0
    | 'o' -> 1
    | 'y' -> 2
    | 'g' -> 3
    | 'b' -> 4
    | 'v' -> 5
    | _ -> invalidArg (nameof c) "Not a valid waypoint"


let inline distance (from: int) (target: int) : int =
    (target - from + ColorCount - 1) % ColorCount + 1

let solve (input: string) : string =
    input.TrimEnd('\n').ToCharArray()
    |> Array.map colorIndex
    |> Array.append [| 0 |] // the robot starts on red
    |> Array.pairwise
    |> Array.sumBy (fun (from, target) -> distance from target)
    |> string
