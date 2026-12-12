use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use crate::store::Store;

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub url: String,
    pub store: Store,
    pub description: Option<String>,
}