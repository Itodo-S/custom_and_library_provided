//  examples of Result
pub fn run() {
    // Helper: parse a number, return Result
    fn parse_to_i32(input: &str) -> Result<i32, std::num::ParseIntError> {
        input.trim().parse::<i32>()
    }

    // 1) Handle with match
    match parse_to_i32("123") {
        Ok(n) => println!("Result match ok: {}", n),
        Err(e) => println!("Result match err: {}", e),
    }

    // 2) Use unwrap_or_else
    let n = parse_to_i32("oops").unwrap_or_else(|_| -1);
    println!("Result unwrap_or_else: {}", n);

    // 3) Propagate with ? in a small wrapper
    fn add_two_numbers(a: &str, b: &str) -> Result<i32, std::num::ParseIntError> {
        let x = parse_to_i32(a)?;
        let y = parse_to_i32(b)?;
        Ok(x + y)
    }
    println!("Result ? propagation: {:?}", add_two_numbers("7", "8"));
}


