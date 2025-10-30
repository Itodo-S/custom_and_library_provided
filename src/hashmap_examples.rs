use std::collections::HashMap;

// examples of HashMap
pub fn run() {
    // 1) Insert and get
    let mut scores: HashMap<&str, i32> = HashMap::new();
    scores.insert("Alice", 10);
    scores.insert("Bob", 7);
    println!("get Alice: {:?}", scores.get("Alice"));

    // 2) Iterate
    for (name, score) in &scores {
        println!("iter: {} -> {}", name, score);
    }

    // 3) Update with entry API
    scores.entry("Bob").and_modify(|s| *s += 5).or_insert(0);
    scores.entry("Carol").or_insert(3);
    println!("after updates: {:?}", scores);
}


