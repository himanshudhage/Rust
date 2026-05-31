fn main() {
    let a: i32 = 10;
    let b: u32 = 20;

    // u8
    // u16
    // u32
    // u64
    // u128
    // usize

    //float
    //all floating point numbers are signed
    let x: f32 = 3.14;
    let y: f64 = 2.718;

    //char
    let c: char = 'A';
    let emoji: char = '😊';

    //boolean
    let is_active: bool = true;

    //tuple type
    // a tuple is a way to store multiple values in one variable, even if they are of different types.

    let person = ("Himanshu", 21, 5.8);

    println!("{}", person.0);
    println!("{}", person.1);
    println!("{}", person.2);

    let (x, y, z) = person;

    println!("x is {x}");

    let mut him = ("himanshu", 21, 100);

    changevalues(&mut him);

    println!("{} {} {}", him.0, him.1, him.2);

    fn changevalues(him: &mut (&str, i32, i32)) {
        him.0 = "him";
        him.1 = 22;
        him.2 = 90;
    }

    //array
    // Array = list of values (same type, fixed size)
    let numbers = [1, 2, 3, 4, 5];
    println!("{}", numbers[0]); // first element
}
