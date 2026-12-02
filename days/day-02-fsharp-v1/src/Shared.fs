module Day02.Shared

open System

let waypointBoundary = 6

let waypointToValue (waypointChar: char) : int =
    match waypointChar with
    | 'r' -> 1
    | 'o' -> 2
    | 'y' -> 3
    | 'g' -> 4
    | 'b' -> 5
    | 'v' -> 6
    | _ -> failwith "Not valid waypoint"

let distanceToEqual () : int = waypointBoundary
let distanceToLesser (a: int) (b: int) : int = waypointBoundary - a + b
let distanceToGreater (a: int) (b: int) = b - a

let waypointDistanceBetween(waypointStart: int) (waypointEnd: int) : int =
    //printf $"Start: {waypointStart} End: {waypointEnd} \n"
    match waypointStart with
    | n when waypointEnd.Equals n -> distanceToEqual()
    | n when n < waypointEnd -> distanceToGreater n waypointEnd
    | n when n > waypointEnd -> distanceToLesser n waypointEnd
    | _ -> failwith "Unreachable"

let mapWaypointsToValues (span: ReadOnlySpan<char>) : int[] =
    let count = span.Length - 1
    let result = Array.zeroCreate<int> (count + 1)
    
    for i = 0 to count do
        result[i] <- waypointToValue span[i]
        
    result
    
let mapWaypointPairs (waypointsValues: int[]) : int[] =
    // it ends when the second last element sends the last as next
    let count = waypointsValues.Length - 1
    let result = Array.zeroCreate<int> (count + 1)

    for i = 0 to count - 1 do
        let iNext = i + 1
        result[i] <- waypointDistanceBetween waypointsValues[i] waypointsValues[iNext]

    result
