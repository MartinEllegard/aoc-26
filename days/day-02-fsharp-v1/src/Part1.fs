module Day02.Part1

open System

open Day02.Shared
// The waypoints appear in a repeating pattern of six colors: red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)
// Travel distance is how far between each char in waypoints
// note, you can not skip the sequence in the list
// r to o = 1
// r to y = 2
// r to r = 6

// Named `solve` rather than `process`: `process` is reserved for future use
// in F# and triggers warning FS0046.
let solve (input: string) : string =
    let robot_program = input.TrimEnd('\n').AsSpan()
    
    let waypointValues = mapWaypointsToValues robot_program
    let travel_distances = mapWaypointPairs waypointValues

    let result = Array.zeroCreate<int> (travel_distances.Length + 1)
    result[0] <- waypointDistanceBetween 1 waypointValues[0]
    
    for i = 0 to travel_distances.Length - 1 do
      result[(i + 1)] <- travel_distances[i]
    //for i = 0 to travel_distances.Length - 1 do
        //printf $"Distance:{travel_distances[i]} \n"
    let total = Array.sum result
    

    string total
