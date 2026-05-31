struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    //&self here we used & to give reference else this value will move
    fn calculate_area(&self) -> u32 {
        self.height * self.width
    }
}

fn main() {
    let rect = Rectangle {
        width: 32,
        height: 65,
    };
    let rect2 = Rectangle {
        width: 90,
        height: 90,
    };

    // Correct way to call the method
    let area = rect.calculate_area();
    let area2 = rect2.calculate_area();
    println!("the area of rectangle is {} {}", area,area2);
}