use axum::{routing::get, Router};
use crate::state::AppState;
use crate::handlers::games::{get_games, get_game_by_id};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/luna/games", get(get_games))
        .route("/luna/games/{id}", get(get_game_by_id))
}