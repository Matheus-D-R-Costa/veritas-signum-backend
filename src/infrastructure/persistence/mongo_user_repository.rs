use crate::domain::entities::user::User;
use crate::domain::error::DomainError;
use crate::domain::repositories::user_repository::UserRepository;
use crate::domain::types::UserId;
use async_trait::async_trait;
use mongodb::{Collection, Database, bson::doc};

pub struct MongoUserRepository {
    collection: Collection<User>,
}

impl MongoUserRepository {
    pub fn new(db: &Database) -> Self {
        Self {
            collection: db.collection("users"),
        }
    }
}

#[async_trait]
impl UserRepository for MongoUserRepository {
    async fn create(&self, mut user: User) -> Result<User, DomainError> {
        if self.find_by_email(&user.email).await?.is_some() {
            return Err(DomainError::AlreadyExists);
        }

        let result = self
            .collection
            .insert_one(&user, None)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))?;

        user.id = Some(UserId::new(result.inserted_id.as_object_id().ok_or_else(
            || DomainError::DatabaseError("Failed to get inserted ID".to_string()),
        )?));

        Ok(user)
    }

    async fn find_by_email(&self, email: &str) -> Result<Option<User>, DomainError> {
        self.collection
            .find_one(doc! { "email": email }, None)
            .await
            .map_err(|e| DomainError::DatabaseError(e.to_string()))
    }
}
