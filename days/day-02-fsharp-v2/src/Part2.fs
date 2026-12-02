module Day02.Part2

open System
open Day02.Shared

let private visitOrder = [| 0; 5; 4; 3; 2; 1 |]

let solve (input: string) : string =
    let program = input.AsSpan().TrimEnd('\n')
    let counts = Array.zeroCreate<int> ColorCount
    for c in program do
        let i = colorIndex c
        counts[i] <- counts[i] + 1
    let mutable position = 0
    let mutable total = 0
    for color in visitOrder do
        let n = counts[color]
        if n > 0 then
            total <- total + distance position color + (n - 1) * ColorCount
            position <- color
    string total