use anyhow::Result;
use mongodb::{Client, Database};

pub async fn create_mongo_db(mongo_uri: &str, mongo_db: &str) -> Result<Database> {
    let client = Client::with_uri_str(mongo_uri).await?;
    Ok(client.database(mongo_db))
}
