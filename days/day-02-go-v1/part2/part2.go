// Package part2 solves part 2 of day 2.
package part2

import (
	"strconv"
	"strings"

	"day-02-go-v1/colorwheel"
)

// visitOrder is the fixed order in which colours are visited, starting from
// Red: counter-clockwise after Red (Red, Violet, Blue, Green, Yellow, Orange).
var visitOrder = [colorwheel.ColorCount]colorwheel.Color{
	colorwheel.Red,
	colorwheel.Violet,
	colorwheel.Blue,
	colorwheel.Green,
	colorwheel.Yellow,
	colorwheel.Orange,
}

// Process returns the total clockwise distance travelled when each colour
// in the input is visited once in a fixed order, with every repeat of a
// colour costing one extra lap. It panics if the input contains an invalid
// symbol.
func Process(input string) string {
	totalDistance, err := solve(strings.TrimSpace(input))
	if err != nil {
		panic(err)
	}
	return strconv.Itoa(totalDistance)
}

func solve(program string) (int, error) {
	var symbolCounts [colorwheel.ColorCount]int
	for index := range len(program) {
		color, err := colorwheel.Parse(program[index])
		if err != nil {
			return 0, err
		}
		symbolCounts[color]++
	}

	currentColor := colorwheel.Red
	totalDistance := 0
	for _, targetColor := range visitOrder {
		occurrences := symbolCounts[targetColor]
		if occurrences == 0 {
			continue
		}
		totalDistance += colorwheel.ClockwiseDistance(currentColor, targetColor) +
			(occurrences-1)*colorwheel.ColorCount
		currentColor = targetColor
	}
	return totalDistance, nil
}
