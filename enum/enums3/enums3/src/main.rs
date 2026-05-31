enum Message
{
    Write(String),
    Quit,
}

impl Message
{
    fn call(&self)
    {
        match self{
            Message::Write(text)=>println!("message is : {}",text),
            Message::Quit=>println!("Quit"),
        }
    }
}
fn main() {
    
    let m = Message::Write(String::from("hello this is a message"));
    m.call();
}
