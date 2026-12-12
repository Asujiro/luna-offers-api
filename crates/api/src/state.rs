use std::sync::Arc;
use db::repositories::GameRepository;


#[derive(Clone)]
pub struct AppState {
    pub game_repository: Arc<dyn GameRepository>,
}