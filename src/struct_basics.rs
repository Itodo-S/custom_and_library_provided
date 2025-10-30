// examples of struct basics
pub fn run() {
    // 1) Classic struct with named fields
    #[derive(Debug)]
    struct User {
        id: u32,
        name: String,
    }

    let mut u = User { id: 1, name: String::from("Alice") };
    u.name.push_str(" Smith"); 
    println!("classic: {:?}", u);

    // 2) Tuple struct (fields have no names)
    #[derive(Debug)]
    struct Color(u8, u8, u8);

    let red = Color(255, 0, 0);
    println!("tuple: {:?} -> R={} G={} B={}", red, red.0, red.1, red.2);

    // 3) Unit-like struct (type-level marker, carries no data)
    #[derive(Debug)]
    struct Marker;

    let _m = Marker;
    println!("unit-like: {:?}", std::any::type_name::<Marker>());
}


