fn main() {
    let mut s = String::from("Hello World");

    let hello = &s[0..5]; //[..5] this means start from 0 and go upto right sided value
    let world = &s[6..11];//[6..] this means start from left sided value and go upto end
    // [..] this means start from begin and go upto end
     

    // s.clear(); // we cant do modification in stirng s bcz we are using reference of it below 
    //but we can modify value after using ref means we can modify it below 10th line here
    println!("{hello} .... {world}");
}
