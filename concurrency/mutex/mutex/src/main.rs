use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let data = Arc::new(Mutex::new(0));

    let data_clone = Arc::clone(&data);

    let handle = thread::spawn(move || {
        let mut value = data_clone.lock().unwrap();
        *value += 1;
    });

    handle.join().unwrap();

    println!("Result: {}", *data.lock().unwrap());
}
// 👉 Arc lets multiple threads share the same data safely