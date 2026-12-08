// Package part2 contains the code specific to part2
package part2

import "day-08-go-v1/shared"

const startOffset = 100_000_000_000_000

func Process(input string) string {
	spec, err := shared.ParseInput(input)
	if err != nil {
		panic(err.Error())
	}
	spec.PasswordStart = spec.PasswordStart + startOffset

	password := shared.GetPassword(spec)

	return password
}
