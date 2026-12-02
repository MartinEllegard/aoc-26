module Day02.Part2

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

let private visitOrder = [ 0; 5; 4; 3; 2; 1 ]

let inline distance (from: int) (target: int) : int =
    (target - from + ColorCount - 1) % ColorCount + 1

let solve (input: string) : string =
    let counts =
        input.TrimEnd('\n').ToCharArray() |> Array.countBy colorIndex |> Map.ofArray

    visitOrder
    |> List.choose (fun color -> counts |> Map.tryFind color |> Option.map (fun n -> color, n))
    |> List.fold
        (fun (position, total) (color, n) -> color, total + distance position color + (n - 1) * ColorCount)
        (0, 0)
    |> snd
    |> string
