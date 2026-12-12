mod handlers;
mod routes;
mod state;

use std::sync::Arc;
use db::sqlite::SqliteGameRepository;
use models::{Game, Store};
use state::AppState;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::games::get_games,
        handlers::games::get_game_by_id,
    ),
    components(schemas(Game, Store)),
    info(
        title = "Luna Offers API",
        version = "0.1.0",
        description = "REST API for current free Amazon Luna game offers"
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:luna.db".to_string());
    let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());

    let repo = SqliteGameRepository::connect(&database_url)
        .await
        .expect("Failed to connect to database");
    let app_state = AppState {
        game_repository: Arc::new(repo),
    };

    let app = routes::luna_games::router()
        .with_state(app_state)
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()));

    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("Failed to bind address");

    println!("Listening on http://{bind_addr}");
    println!("Swagger UI available at http://{bind_addr}/swagger-ui");
    axum::serve(listener, app).await.unwrap();
}
