use mongodb::{Client, Database, options::ClientOptions};

pub struct AppState {
    pub(crate) db: Database,
}

impl AppState {
    pub fn new(client_options: ClientOptions) -> Self {
        let client = Client::with_options(client_options).unwrap();
        Self {
            db: client.database("dog_walking_bookings"),
        }
    }
}
