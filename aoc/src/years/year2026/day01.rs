use anyhow::{Result, anyhow};

type SolverInput = ();
type ParserOutput = ();

pub fn parse_input(file: &[u8]) -> Result<ParserOutput> {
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

    const EXAMPLE: &[u8] = concat_line!(
        "57",
        "57",
        "55",
        "57",
        "76",
        "78",
        "57",
        "45",
        "43",
        "78",
        "43",
        "76",
        "43",
        "78",
        "57",
        "45",
        "57",
        "76",
        "43",
        "43",
        "76",
    )
    .as_bytes();

    #[test]
    fn parse_example() {
        let parsed = rules::parse_expect!(EXAMPLE, "example");
        assert_eq!(
            parsed,
            todo!()
        );
    }

    rules::make_test_for_day!(example, EXAMPLE, 3, 6);
}