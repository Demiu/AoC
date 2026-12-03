use std::cmp::Ordering;

type ParserOutput = Vec<u8>;
type SolverInput = [u8];

pub fn parse_input(file: &[u8]) -> Option<ParserOutput> {
    todo!()
}

pub fn solve_part1(input: &SolverInput) -> u32 {
    todo!()
}

pub fn solve_part2(input: &SolverInput) -> u32 {
    todo!()
}

#[cfg(test)]
mod test {
    use concat_with::concat_line;

    use super::*;

    const EXAMPLE: &[u8] = concat_line!("obbvb").as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        assert_eq!(parsed, [1, 4, 4, 5, 4]);
    }

    rules::make_test_for_day!(example, EXAMPLE, 16, 25);
}
