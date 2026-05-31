
struct User
{
    active:bool,
    username:String,
    email:String,
    sign_in_count:u64,
}

fn main() {
    let user_1 = build_user
    {
        username:String::from("himanshu"),
        email:String::from("himanshudhage@gmail.com"),
    };
    // now build user fucntion is giving ownership to user_1
}

fn build_user(username:String,email:String)->User{
 User{
    username:username,
    email:email,
    active:true,
    sign_in_count:0,
 };
}