use axum::{routing::get, Router};
use crate::state::AppState;
use crate::handlers::games::{get_games, get_game_by_id};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/LunaGames", get(get_games))
        .route("/LunaGames/{id}", get(get_game_by_id))
}