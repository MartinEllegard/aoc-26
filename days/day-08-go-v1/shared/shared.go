// Package shared contains the code shared between part1 and part2
package shared

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
)

type SeedSpecs struct {
	Seed           string
	PasswordStart  uint64
	PasswordLength uint64
}

type Precalculation struct {
	ContainerSize    uint64
	IterationsNeeded uint64
}

// StepsNeeded returns the smallest N with N(N+1)/2 >= missing.
func StepsNeeded(missing uint64) uint64 {
	steps := uint64(math.Ceil((math.Sqrt(float64(1+8*missing)) - 1) / 2))
	// guard against float rounding at the boundaries
	for steps*(steps+1)/2 < missing {
		steps++
	}
	for steps > 0 && (steps-1)*steps/2 >= missing {
		steps--
	}
	return steps
}

// LetterAt returns the letter at 1-indexed position p of the extended string.
// p must be bigger than 0
func (spec *SeedSpecs) LetterAt(p uint64) byte {
	seedLen := uint64(len(spec.Seed))
	for p > seedLen {
		n := StepsNeeded(p - seedLen)
		lenBefore := seedLen + (n-1)*n/2
		p = 2*n - (p - lenBefore)
	}
	return spec.Seed[p-1]
}

func GetPassword(spec *SeedSpecs) string {
	buf := make([]byte, 0, spec.PasswordLength)
	for i := uint64(0); i < spec.PasswordLength; i++ {
		buf = append(buf, spec.LetterAt(spec.PasswordStart+i))
	}
	return string(buf)
}

func ParseInput(input string) (*SeedSpecs, error) {
	lines := strings.Split(strings.TrimRight(input, "\n"), "\n")
	if len(lines) != 3 {
		return nil, errors.New("malformed input")
	}
	_, seed, found := strings.Cut(lines[0], ": ")
	if !found || len(seed) < 2 {
		return nil, errors.New("malformed or to short seed line")
	}

	_, passwordStartString, found := strings.Cut(lines[1], ": ")
	if !found {
		return nil, errors.New("malformed password start line")
	}

	passwordStart, psError := strconv.ParseUint(passwordStartString, 10, 32)
	if psError != nil {
		return nil, fmt.Errorf("parse password start: %w", psError)
	}
	if passwordStart < 1 {
		return nil, errors.New("start is 0")
	}

	_, passwordLenString, found := strings.Cut(lines[2], ": ")
	if !found {
		return nil, errors.New("malformed password length line")
	}

	passwordLength, plError := strconv.ParseUint(passwordLenString, 10, 32)
	if plError != nil {
		return nil, fmt.Errorf("parse password length: %w", plError)
	}

	return &SeedSpecs{
		Seed:           seed,
		PasswordStart:  passwordStart,
		PasswordLength: passwordLength,
	}, nil
}
