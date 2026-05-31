
#[derive(Debug)]

enum UsState
{
    Alabama,
    Alaska,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn main() {
   let temp = Coin::Quarter(UsState::Alabama);
    value_in_cent(temp);
}

fn value_in_cent(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("this is penny");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => 
        {
            println!("state is {:?}",state);
            20
        },
    }
}
