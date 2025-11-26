use mongodb::{Client, Database, options::ClientOptions};

#[derive(Clone)]
pub struct Db {
    pub database: Database,
}

impl Db {
    pub async fn new(mongo_uri: &str, db_name: &str) -> Self {
        let mut client_options = ClientOptions::parse(mongo_uri)
            .await
            .expect("Failed to parse MongoDB URI");

        client_options.app_name = Some("Veritas Signum Backend".to_string());

        let client =
            Client::with_options(client_options).expect("Failed to initialize MongoDB client");
        let database = client.database(db_name);

        tracing::info!("Connected to MongoDB: {}", db_name);

        Self { database }
    }

    pub async fn ensure_indexes(&self) {
        use mongodb::{IndexModel, bson::doc, options::IndexOptions};

        tracing::info!("Ensuring database indexes...");

        let user_index = IndexModel::builder()
            .keys(doc! { "email": 1 })
            .options(IndexOptions::builder().unique(true).build())
            .build();

        self.database
            .collection::<mongodb::bson::Document>("users")
            .create_index(user_index, None)
            .await
            .expect("Failed to create user email index");

        let proof_hash_index = IndexModel::builder()
            .keys(doc! { "hash": 1 })
            .options(IndexOptions::builder().unique(true).build())
            .build();

        let proof_user_index = IndexModel::builder().keys(doc! { "user_id": 1 }).build();

        self.database
            .collection::<mongodb::bson::Document>("proofs")
            .create_indexes(vec![proof_hash_index, proof_user_index], None)
            .await
            .expect("Failed to create proof indexes");

        tracing::info!("Database indexes ensured.");
    }
}
