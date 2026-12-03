package part2

import (
	"os"
	"testing"
)

func TestExample(t *testing.T) {
	input, err := os.ReadFile("../example2.txt")
	if err != nil {
		t.Fatal(err)
	}
	if got, want := Process(string(input)), "103"; got != want {
		t.Errorf("Process(example2) = %q, want %q", got, want)
	}
}

func TestSolveRejectsInvalidSymbol(t *testing.T) {
	if _, err := solve("obxb"); err == nil {
		t.Error("solve(\"obxb\") returned no error, want one")
	}
}
