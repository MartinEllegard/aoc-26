
module Day02.Part2

open System
open Day02.Shared

let getRank = function
    | 1 -> 1
    | 6 -> 2
    | 5 -> 3
    | 4 -> 4
    | 3 -> 5
    | 2 -> 6
    | _ -> 7 // Fallback for any unexpected numbers

let solve (input: string) : string =
    let robot_program = input.TrimEnd('\n').AsSpan()
    let robot_as_array = robot_program.ToArray()

    let waypointValuesUnsorted = mapWaypointsToValues robot_program
    let waypointValuesSorted = waypointValuesUnsorted |> Array.sortBy getRank 
    
    let travel_distances = mapWaypointPairs waypointValuesSorted

    let result = Array.zeroCreate<int> (travel_distances.Length + 1)
    result[0] <- waypointDistanceBetween 1 waypointValuesSorted[0]
    
    for i = 0 to travel_distances.Length - 1 do
      result[(i + 1)] <- travel_distances[i]
    //for i = 0 to travel_distances.Length - 1 do
        //printf $"Distance:{travel_distances[i]} \n"
    let total = Array.sum result
    

    string total
