



mod database
{
    
    pub enum Status
    {
        Connected,
        Interrupted,
    }
    
    pub fn connect_to_database()->Status
    {
        //connect to db
        Status::Connected
    }
    
    pub fn get_user()
    {
        //fetch the user from db and return
    }
}

pub mod auth_utils
{

    pub fn login(cred:models::Credentials)
    {
        // try to login the user
        crate::database::get_user();
    }

    pub mod models
    {
    pub struct Credentials
    {
        pub username:String,
        pub password:String,
    }
    }
}


pub fn authenticate(cred:auth_utils::models::Credentials)
{
    if let database::Status::Connected = database::connect_to_database()
    {
        auth_utils::login(cred);
    }
}

