// examples of casting/coercing references 
pub fn run() {
    let owned = String::from("hello");
    let borrowed: &str = &owned; 
    println!("&String -> &str: {}", borrowed);

    // 2) 
    let nums = vec![1, 2, 3];
    let slice: &[i32] = &nums; 
    println!("&Vec<T> -> &[T]: first={} len={}", slice[0], slice.len());

    // 3) 
    let boxed = Box::new(123);
    let as_ref: &i32 = &*boxed;
    let display_ref: &dyn std::fmt::Display = as_ref; 
    println!("Box<T> -> &T, &T -> &dyn Display: {}", display_ref);
}


