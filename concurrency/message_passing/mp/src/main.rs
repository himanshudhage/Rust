use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let msg = String::from("hi");
        tx.send(msg).unwrap();
        // println!("msg is {}", msg); ❌ removed (ownership moved)
    });

    let received = rx.recv().unwrap();
    println!("Got {}", received);
}
// Spawned thread → sends "hi" → Main thread receives → prints "Got hi"
// unwrap means : "Give me the value if everything is OK, otherwise crash the program"
