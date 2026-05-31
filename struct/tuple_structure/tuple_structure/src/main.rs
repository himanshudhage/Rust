struct Color(u8, u8, u8);
struct Point(u8, u8, u8);

fn main() {
    let red: Color = Color(100, 0, 0);
    set_bg_color(red);

    let point: Point = Point(30, 40, 90);
    move_point(point);
}

fn set_bg_color(color: Color) {
    println!(
        "Setting Background Color R={}, G={}, B={}",
        color.0, color.1, color.2
    );
}

fn move_point(point: Point) {
    println!(
        "Moving point to x={}, y={}, z={}",
        point.0, point.1, point.2
    );
}