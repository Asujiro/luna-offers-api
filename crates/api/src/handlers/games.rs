use axum::{Json, extract::{Path, Query, State}, http::StatusCode};
use serde::Deserialize;
use utoipa::IntoParams;
use models::{Game, RepositoryError, Store};
use crate::state::AppState;

#[derive(Deserialize, IntoParams)]
pub struct GameQuery {
    pub store: Option<Store>,
}

pub fn map_err(err: RepositoryError) -> StatusCode {
    match err {
        RepositoryError::NotFound => StatusCode::NOT_FOUND,
        RepositoryError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

#[utoipa::path(
    get,
    path = "/luna/games",
    params(GameQuery),
    responses(
        (status = 200, description = "List of available Luna games", body = [Game]),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_games(State(state): State<AppState>, Query(query): Query<GameQuery>) -> Result<Json<Vec<Game>>, StatusCode> {
    let games = state.game_repository.get_all(query.store).await.map_err(map_err)?;
    Ok(Json(games))
}

#[utoipa::path(
    get,
    path = "/luna/games/{id}",
    params(
        ("id" = String, Path, description = "Game ID")
    ),
    responses(
        (status = 200, description = "Game found", body = Game),
        (status = 404, description = "Game not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn get_game_by_id(State(state): State<AppState>, Path(id): Path<String>) -> Result<Json<Game>, StatusCode> {
    let game = state.game_repository.get_by_id(&id).await.map_err(map_err)?;
    Ok(Json(game))
}