mod struct_basics;
mod impl_structs;
mod enums_examples;
mod option_examples;
mod result_examples;
mod hashmap_examples;
mod reference_casting;

fn main() {
    println!("=== Struct basics ===");
    struct_basics::run();

    println!("\n=== Adding functions to structs (impl) ===");
    impl_structs::run();

    println!("\n=== Enums ===");
    enums_examples::run();

    println!("\n=== Option ===");
    option_examples::run();

    println!("\n=== Result ===");
    result_examples::run();

    println!("\n=== HashMap ===");
    hashmap_examples::run();

    println!("\n=== Casting/coercing of references ===");
    reference_casting::run();
}
