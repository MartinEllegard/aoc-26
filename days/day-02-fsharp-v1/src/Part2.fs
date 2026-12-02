module Day02.Part2

open System
open Day02.Shared

let getRank =
    function
    | 1 -> 1
    | 6 -> 2
    | 5 -> 3
    | 4 -> 4
    | 3 -> 5
    | 2 -> 6
    | _ -> failwith "Not in rank"

let solve (input: string) : string =
    let program = input.TrimEnd('\n').AsSpan()

    let waypointValues = mapWaypointsToValues program |> Array.sortBy getRank

    let distances = mapWaypointPairs waypointValues

    let result = Array.zeroCreate<int> (distances.Length + 1)
    result[0] <- waypointDistanceBetween 1 waypointValues[0]

    for i = 0 to distances.Length - 1 do
        result[(i + 1)] <- distances[i]

    let total = Array.sum result


    string total
