fn main() {
    let rect = (30,40);
    let area = calculate_area(rect);

    println!("area of rectangle is {area}");
}

fn calculate_area(dimensions:(u32,u32))->u32{
    let (width,height) = dimensions;
    width*height
}
