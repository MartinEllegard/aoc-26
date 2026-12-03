// Package colorwheel models a wheel of six colours that is walked clockwise.
package colorwheel

import "fmt"

// Color is a position on the colour wheel.
type Color int

// The colours in clockwise order.
const (
	Red Color = iota
	Orange
	Yellow
	Green
	Blue
	Violet
)

// ColorCount is the number of colours on the wheel.
const ColorCount = int(Violet) + 1

// Parse converts a symbol (one of "roygbv") into its Color.
func Parse(symbol byte) (Color, error) {
	switch symbol {
	case 'r':
		return Red, nil
	case 'o':
		return Orange, nil
	case 'y':
		return Yellow, nil
	case 'g':
		return Green, nil
	case 'b':
		return Blue, nil
	case 'v':
		return Violet, nil
	}
	return 0, fmt.Errorf("invalid color symbol %q", symbol)
}

// ClockwiseDistance returns the number of steps, from 1 to ColorCount,
// needed to travel clockwise from one colour to another. Staying on the
// same colour costs a full lap.
func ClockwiseDistance(from, to Color) int {
	return (int(to)-int(from)+ColorCount-1)%ColorCount + 1
}
