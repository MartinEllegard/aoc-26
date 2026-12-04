// Every line in the input is a barcode
// Barcodes consist of an ordered list of any 6 of these colors:
// (r)ed, (o)range, (y)ellow, (g)reen, (b)lue and (v)iolet.

// Problem:
// Barcodes are scrambled with ? and need to be reprinted
// Barcode printer charges per instruction not length of barcode
// Color = 1 instruction. Repeats color list until correct length of barcode is reached
// Memory of printer is cleared after print so instructions can't be reused
// To print: `rgbrgbrgbr`
// You can do `rgbrgbrgbr`, but that is more expensive than give `rgb` that repeats until `rgbrgbrgbr` is reached.

// The next barcode `?rv` contains an illegible color.
// When encountering illegible colors you can have the printer produce any legible color.
// `orv` would produce an okay output, but is inefficient as `vr` would produce `vrv` which is also okay

// `o??v???y`would require at least 5 instructions to produce. `ovyvo` will produce an okay output of `ovyvoovy`

// Goal
// find the minimum instructions needed to reprint all the barcodes

use crate::shared::find_minimum_instructions;

pub fn process(input: &str) -> String {
    input
        .lines()
        .map(|line| find_minimum_instructions(line.as_bytes()))
        .sum::<usize>()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let input = include_str!("../example1.txt");
        assert_eq!(process(input), "16");
    }

    #[test]
    fn blank_line_contributes_zero() {
        assert_eq!(process("rgb\n\nrgb"), "6");
    }
}
