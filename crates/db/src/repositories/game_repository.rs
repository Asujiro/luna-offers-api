use async_trait::async_trait;
use models::{Game, Store, RepositoryError};

#[async_trait]
pub trait GameRepository: Send + Sync {
    
    async fn get_all(&self, store: Option<Store>) -> Result<Vec<Game>, RepositoryError>;

    async fn get_by_id(&self, id: &str) -> Result<Game, RepositoryError>;

    async fn upsert(&self, game: &Game) -> Result<(), RepositoryError>;

    async fn delete_all(&self) -> Result<(), RepositoryError>;

    async fn sync_games(&self, games: &[Game]) -> Result<(), RepositoryError>;

}