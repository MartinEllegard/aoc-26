// Package part1 contains the code specific to part1
package part1

import (
	"day-08-go-v1/shared"
)

func Process(input string) string {
	spec, err := shared.ParseInput(input)
	if err != nil {
		panic(err.Error())
	}
	password := shared.GetPassword(spec)

	return password
}

// calcContainerRequiredSize and genPasswordContainer was used in the initial solution of Part 1
// If part2 were to be tried solved in the same way with the new offset it would lead to a buffer alloc of ~100TB
// after finding a solution to part2 the same way was implemented for part1 since it was faster
// leaving original part1 solution commented out for refrence of progress

// func calcContainerRequiredSize(spec *shared.SeedSpecs) *shared.Precalculation {
// 	// Find length needed to contain the password
// 	// L = length of seed
// 	// D = (passwordStart + passwordLength - 1) - L
// 	// N = ceil( (sqrt(1 + 8D) - 1) / 2 )
// 	// Result = L + N(N+1)/2
// 	seedLen := uint64(len(spec.Seed))
// 	target := spec.PasswordStart + spec.PasswordLength - 1
// 	if target <= seedLen {
// 		// seed already contains the password
// 		return &shared.Precalculation{
// 			ContainerSize:    seedLen,
// 			IterationsNeeded: uint64(0),
// 		}
// 	}
// 	missing := target - seedLen
//
// 	steps := shared.StepsNeeded(uint64(missing))
//
// 	return &shared.Precalculation{
// 		ContainerSize:    seedLen + steps*(steps+1)/2,
// 		IterationsNeeded: steps,
// 	}
// }
//
// func genPasswordContainer(spec *shared.SeedSpecs, precalculation *shared.Precalculation) string {
// 	buf := make([]byte, 0, precalculation.ContainerSize)
// 	buf = append(buf, spec.Seed...)
// 	for n := 1; n <= int(precalculation.IterationsNeeded); n++ {
// 		for j := 2*n - 2; j >= n-1; j-- {
// 			buf = append(buf, buf[j])
// 		}
// 	}
// 	return string(buf)
// }
//
// func Process(input string) string {
// 	spec, err := shared.ParseInput(input)
// 	if err != nil {
// 		panic(err.Error())
// 	}
// 	precalculation := calcContainerRequiredSize(spec)
//
// 	passwordContainer := genPasswordContainer(spec, precalculation)
//
// 	password := passwordContainer[spec.PasswordStart-1 : spec.PasswordStart+spec.PasswordLength-1]
// 	return password
// }
