fn main() {
    let num1 = divide(10, 2);
    let num2 = divide(10, 0);

    print_result(num1);
    print_result(num2);
}

// function that may return value or not
fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None // no value
    } else {
        Some(a / b) // value exists
    }
}

// function to print result
fn print_result(result: Option<i32>) {
    match result {
        Some(value) => println!("Result = {}", value),
        None => println!("Cannot divide by zero"),
    }
}