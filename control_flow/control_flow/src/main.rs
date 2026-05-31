fn main() {
    let y = 13;
    let x = if y == 10 {10} else {20};
    println!("{}", x);

    let mut num = 1;

    loop {
        println!("run forever");
        num += 1;
        
        if num == 5 
        {
            continue;
        }

        if num == 10
        {
            break;
        }
    }
    
    'outer: loop {
        loop {
            println!("inner loop");

            break 'outer; // breaks outer loop
        }
    }

    let arr = [1,2,3,4,5,6];

        let mut index = 0;
       

        // index < arr.len()
        while index < 6 {
            println!("the index is {} and the value is {}",index,arr[index]);
            index+=1;
        }

        for x in arr{
            println!("value of x is {}",x);
        }

        for x in 1..10
        {
            println!("{}",x);
        }
}