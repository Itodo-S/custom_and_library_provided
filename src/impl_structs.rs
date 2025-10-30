// examples of adding functions to structs
pub fn run() {
    #[derive(Debug)]
    struct Rectangle {
        width: u32,
        height: u32,
    }

    impl Rectangle {
        // 1) Associated function (constructor-style)
        fn new(width: u32, height: u32) -> Self {
            Self { width, height }
        }

        // 2) Method using &self
        fn area(&self) -> u32 {
            self.width * self.height
        }

        // 3) Method taking &mut self
        fn make_square(&mut self) {
            let side = self.width.min(self.height);
            self.width = side;
            self.height = side;
        }
    }

    let mut r = Rectangle::new(10, 6);
    println!("rect: {:?}, area={}", r, r.area());
    r.make_square();
    println!("rect after make_square: {:?}, area={}", r, r.area());
}


