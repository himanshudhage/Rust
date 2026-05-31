fn main() {
my_function(5, true);

let y = {
    let x = 3;
    x + 1
   // if we do not add semicolon to return a value 
   // so this is a expression
};
println!("the value of y is: {y}");
}

//it is compulsory to give type of variable at function parameter
fn my_function(x:i32 , y:bool)
{
    println!("hello from my fucntion {x} {y}");
}

