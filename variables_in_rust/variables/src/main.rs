fn main() {
    println!("Hello, world!");

    const PI:u8 = 10;//we should give type to const unlike others (let)
    //const can be declare in any scope including global scope
}

// fn main() {
//     let apples: i32 = 10;
//     println!("apples {apples}");

//     let apples: i32 = apples + 20;

//     println!("apples {apples}");
// }
// apples 10
// apples 30


// fn main() {
//     let x = 5;

//     let x = x + 1;

//     {
//         let x = x * 2;
//         println!("The value of x in the inner scope is: {x}");
//     }

//     println!("The value of x is: {x}");
// }
// The value of x in the inner scope is: 12
// The value of x is: 6