

pub struct Credentials
{
    pub username:String,
    pub password:String,
}

enum Status
{
    Connected,
    Interrupted,
}

fn connect_to_database()->Status
{
    //connect to db
    Status::Connected
}

fn get_user()
{
    //fetch the user from db and return
}

fn login(cred:Credentials)
{
    // try to login the user
    get_user();
}

pub fn authenticate(cred:Credentials)
{
    if let Status::Connected = connect_to_database()
}