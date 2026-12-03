// Package part1 solves part 1 of day 2.
package part1

import (
	"strconv"
	"strings"

	"day-02-go-v1/colorwheel"
)

// Process returns the total clockwise distance travelled while visiting
// the input's colours in order, starting on Red. It panics if the input
// contains an invalid symbol.
func Process(input string) string {
	totalDistance, err := solve(strings.TrimSpace(input))
	if err != nil {
		panic(err)
	}
	return strconv.Itoa(totalDistance)
}

func solve(program string) (int, error) {
	currentColor := colorwheel.Red
	totalDistance := 0
	for index := range len(program) {
		nextColor, err := colorwheel.Parse(program[index])
		if err != nil {
			return 0, err
		}
		totalDistance += colorwheel.ClockwiseDistance(currentColor, nextColor)
		currentColor = nextColor
	}
	return totalDistance, nil
}
