pub mod auth_utils;

pub fn authenticate(cred:auth_utils::models::Credentials)
{
    if let database::Status::Connected = database::connect_to_database()
    {
        auth_utils::login(cred);
    }
}

mod database;

// this means lib finds do we have any file with 
//name src/database.rs or src/database/mod.rs