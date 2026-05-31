fn main() {
    let mut s = String::from("him");
    s.push_str("anshu");
    println!("stirng is {s}");

    // Double free = trying to free (delete) the same memory twice

    let s1 = String::from("hello");
    let s2 = s1; // ownership moved

    /*
    s2 owns the data
    s1 is no longer valid
    👉 So only one variable frees memory
     */

    // clone = make a full copy of data (especially heap data)

    let s1 = String::from("hello");
    let s2 = s1.clone(); //expensive

    println!("{s1} {s2}");

    fn main() {
        let num: i32 = 15;
        let result: i32 = add(num);

        let name: String = String::from("Piyush Garg");

        // takes_ownership(name); //moved ownership

        println!("Num is {num} and result = {result}");
        println!("Value of name is {name}");
    }

    fn takes_ownership(s: &String) {
        println!("Inside function {s}");
    }

    fn add(x: i32) -> i32 {
        x + 5
    }
}


fn main() {
    let mut s = String::from("data");

    let r1 = &mut s;
    println!("{r1}");
    let r2 = &mut s; // r1 borrowed ended here 
     println!("{r2}");
    let r3 = &mut s;
     println!("{r3}");
}

