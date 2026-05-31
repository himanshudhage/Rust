struct User
{
    active:bool,
    username:String,
    email:String,
    sign_in_count:u64,
}
fn main() {
    let mut user_1 = User{
        email:String::from("himanshu@gmail.com"),
        username:String::from("himanshu"),
        active:true,
        sign_in_count:0,
    };

    println!("the user name is {}",user_1.username);

    let s1 = user_1.username;
    user_1.username = String::from("this is value after move");
    // here we assign new value to username in user_1 beacuse its
    // old value is moved to s1
}
