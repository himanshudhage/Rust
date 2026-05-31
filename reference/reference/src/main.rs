fn main() {
     
     let mut s = String::from("hello");

     s.push_str("Inside Main");

     let len = calculate_length(&mut s);

     println!("the length of {s} is {len}");
}
fn calculate_length(s:&mut String)->usize
{
s.push_str("Hello World");
//we can modify borrowed vaible in another fucntion even if it is borrowed
s.len()
}