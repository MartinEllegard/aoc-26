module Day02.Part1

open System
open Day02.Shared

// Named `solve` rather than `process`: `process` is reserved for future use
// in F# and triggers warning FS0046.
let solve (input: string) : string =
    let program = input.AsSpan().TrimEnd('\n')
    let mutable position = 0
    let mutable total = 0

    for c in program do
        let next = colorIndex c
        total <- total + distance position next
        position <- next

    string total

