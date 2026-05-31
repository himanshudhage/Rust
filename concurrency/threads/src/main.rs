use std::{thread, time::Duration};

fn main() {
    let handle = thread::spawn(||{
        for i in 1..=10{
          println!("hi number {} from the spawned thread",i);
          thread::sleep(Duration::from_millis(1));
        }
    });
    
    // handle.join().unwrap();
    //You are now forcing the program to run in sequence, not really concurrently.

    for i in 1..=5{
        println!("the number {} is from main thread",i);
        thread::sleep(Duration::from_millis(1));
    }
    
}

// 👉 Because the main thread finishes early and kills the program
// the number 1 is from main thread
// hi number 1 from the spawned thread
// the number 2 is from main thread
// hi number 2 from the spawned thread
// hi number 3 from the spawned thread
// the number 3 is from main thread
// hi number 4 from the spawned thread
// the number 4 is from main thread
// hi number 5 from the spawned thread
// the number 5 is from main thread
// hi number 6 from the spawned thread


