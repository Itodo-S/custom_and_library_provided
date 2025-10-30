// examples of Option
pub fn run() {
    // 1) Using match
    let maybe_num: Option<i32> = Some(5);
    let doubled = match maybe_num {
        Some(n) => n * 2,
        None => 0,
    };
    println!("Option match: {}", doubled);

    // 2) Using unwrap_or
    let from_none = None::<i32>.unwrap_or(42);
    println!("Option unwrap_or: {}", from_none);

    // 3) Using map
    let mapped = Some("hello").map(|s| s.len()).unwrap_or(0);
    println!("Option map: {}", mapped);
}


