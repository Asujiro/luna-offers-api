# luna-offers-api

Scrapes current free Amazon Luna (Prime Gaming) game offers with Playwright, stores them in SQLite, and serves them via an Axum REST API.

## Structure

- `crates/models` - shared types (`Game`, `Store`, `RepositoryError`)
- `crates/db` - SQLite repository and migrations (`sqlx`, WAL mode)
- `crates/scraper` - headless Chromium scraper (`playwright-rs`)
- `crates/api` - Axum HTTP server with Swagger UI (`utoipa`)

## Setup

Requires a Rust toolchain (edition 2024) and Playwright Chromium binaries for the scraper.

```bash
git clone https://github.com/Asujiro/luna-offers-api.git
cd luna-offers-api
cargo build --release
```

## Usage

Run the scraper to populate `luna.db`:

```bash
cargo run -p scraper
```

Start the API server:

```bash
cargo run -p api
```

The API listens on `127.0.0.1:3000` by default. You can override the bind address and database path via environment variables:

```bash
BIND_ADDR=127.0.0.1:3000 DATABASE_URL=sqlite:luna.db cargo run -p api
```

## Endpoints

Swagger UI is available at `/swagger-ui` (OpenAPI spec at `/api-docs/openapi.json`).

- `GET /LunaGames` - returns all games. Optional query filter: `?store=luna|epic|gog|ubisoft|ea|other`
- `GET /LunaGames/{id}` - returns a single game by ID (`404` if not found)

Example response:

```json
[
  {
    "id": "example-game-id",
    "name": "Example Game",
    "url": "https://luna.amazon.com/claims/example-game-id",
    "store": "gog",
    "description": "Redeemable on GOG.com"
  }
]
```

## License

[MIT](LICENSE)
