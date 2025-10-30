// examples of enums
pub fn run() {
    // 1) Basic enum with match
    enum Direction { North, South, East, West }

    fn describe(dir: Direction) -> &'static str {
        match dir {
            Direction::North => "going north",
            Direction::South => "going south",
            Direction::East => "going east",
            Direction::West => "going west",
        }
    }
    println!("basic enum: {}", describe(Direction::East));

    // 2) Enum with data
    #[derive(Debug)]
    enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
    }

    let m = Message::Move { x: 3, y: -2 };
    println!("data enum: {:?}", m);

    // 3) Enum with methods
    enum Coin { Penny, Nickel, Dime, Quarter }
    impl Coin {
        fn value_cents(&self) -> u8 {
            match self {
                Coin::Penny => 1,
                Coin::Nickel => 5,
                Coin::Dime => 10,
                Coin::Quarter => 25,
            }
        }
    }
    println!("enum method: quarter={} cents", Coin::Quarter.value_cents());
}


