advent_of_code::solution!(4);

fn valid_pattern(barcode: &str, pattern: &str) -> bool {
    let pattern_size = pattern.chars().count();
    let barcode_size = barcode.chars().count();

    let mut index = pattern_size;
    let mut copy: Vec<char> = pattern.chars().collect();

    while index < barcode.chars().count() {
        let mut offset = 0;
        while offset < pattern_size && index + offset < barcode_size {
            let (a, b) = (
                barcode.chars().nth(index + offset),
                copy.get(offset).copied(),
            );

            match (a, b) {
                (Some('?'), _) => {}
                (Some(a), Some('?')) => copy[offset] = a,
                (a, b) if a != b => return false,
                _ => {}
            }

            offset += 1;
        }

        index += pattern_size;
    }

    true
}

fn instructions_required(barcode: &str) -> usize {
    let mut instructions = 0;

    for i in 1..barcode.len() + 1 {
        let pattern = &barcode[..i];
        if valid_pattern(barcode, pattern) {
            instructions += i;
            break;
        }
    }

    instructions
}

pub fn part_one(input: &str) -> Option<usize> {
    let barcodes: Vec<String> = input.trim().lines().map(str::to_string).collect();

    let mut instructions = 0;
    for barcode in barcodes {
        instructions += instructions_required(&barcode)
    }

    Some(instructions)
}

pub fn part_two(input: &str) -> Option<usize> {
    let barcode = input.replace(char::is_whitespace, "");

    Some(instructions_required(&barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
