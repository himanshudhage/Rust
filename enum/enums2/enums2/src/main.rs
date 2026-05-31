enum Direction {
    up,
    down,
    left,
    right,
}

fn main() {
    let dir = Direction::up;

    match dir {
        Direction::up => println!("up"),
        Direction::down => println!("down"),
        Direction::left => println!("left"),
        Direction::right => println!("right"),
    }
}
