
use auth_services::auth_utils::models::Credentials;
use auth_services::authenticate;

// use auth_services::{authenticate , Credentials};
//auth_services is taken from cargo.toml

fn main() {

    let cred = Credentials{
        username:String::from("himanshudhage"),
        password:String::from("admin123"),
    };
    authenticate(cred);
}
