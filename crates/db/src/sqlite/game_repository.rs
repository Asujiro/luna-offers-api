use models::{Store, Game, RepositoryError};
use sqlx::sqlite::{SqlitePool, SqliteConnectOptions, SqliteJournalMode};
use std::str::FromStr;
use async_trait::async_trait;
use crate::repositories::GameRepository;

fn store_to_str(store: &Store) -> &'static str {
    match store {
        Store::Epic => "epic",
        Store::Gog => "gog",
        Store::Luna => "luna",
        Store::Ubisoft => "ubisoft",
        Store::Ea => "ea",
        Store::Other => "other",
    }
}

fn str_to_store(store: &str) -> Store {
    match store {
        "epic" => Store::Epic,
        "gog" => Store::Gog,
        "luna" => Store::Luna,
        "ubisoft" => Store::Ubisoft,
        "ea" => Store::Ea,
        _ => Store::Other,
    }
}

fn map_err(err: sqlx::Error) -> RepositoryError {
    match err {
        sqlx::Error::RowNotFound => RepositoryError::NotFound,
        _ => RepositoryError::Database(err.to_string()),
    }
}

#[derive(sqlx::FromRow)]
struct GameRow {
    pub id: String,
    pub name: String,
    pub url: String,
    pub store: String,
    pub description: Option<String>,
}

impl From<GameRow> for Game {
    fn from(row: GameRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            url: row.url,
            store: str_to_store(&row.store),
            description: row.description,
        }
    }
}

pub struct SqliteGameRepository {
    pool: sqlx::SqlitePool,
}

impl SqliteGameRepository {
    pub async fn connect(database_url: &str) -> Result<Self, RepositoryError> {
        let options = SqliteConnectOptions::from_str(database_url).map_err(map_err)?.create_if_missing(true).journal_mode(SqliteJournalMode::Wal);
        

        let pool = SqlitePool::connect_with(options).await.map_err(map_err)?;

        sqlx::migrate!("./migrations").run(&pool).await.map_err(|e| RepositoryError::Database(e.to_string()))?;
        
        Ok(Self { pool })
    }

}

#[async_trait]
impl GameRepository for SqliteGameRepository {
    
   async fn delete_all(self: &Self) -> Result<(), RepositoryError>{
        let query = "DELETE FROM games";
        sqlx::query(query).execute(&self.pool).await.map_err(map_err)?;
        Ok(())
    }

    async fn get_by_id(self: &Self, id: &str) -> Result<Game, RepositoryError> {
        let query = "SELECT * FROM games WHERE id = ?";
        let row: GameRow = sqlx::query_as(query).bind(id).fetch_one(&self.pool).await.map_err(map_err)?;
        Ok(row.into())
    }

    async fn upsert(self: &Self, game: &Game) -> Result<(), RepositoryError> {
        let query = "INSERT INTO games (id, name, url, store, description) VALUES (?, ?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET name = excluded.name, url = excluded.url, store = excluded.store, description = excluded.description";
        sqlx::query(query)
            .bind(&game.id)
            .bind(&game.name)
            .bind(&game.url)
            .bind(store_to_str(&game.store))
            .bind(&game.description)
            .execute(&self.pool)
            .await
            .map_err(map_err)?;
        Ok(())
    }

    async fn get_all(self: &Self, store: Option<Store>) -> Result<Vec<Game>, RepositoryError> {
        let query = "SELECT * FROM games WHERE store = ?";
        let rows: Vec<GameRow> = match store {
            Some(store) => sqlx::query_as(query).bind(store_to_str(&store)).fetch_all(&self.pool).await.map_err(map_err)?,
            None => sqlx::query_as("SELECT * FROM games").fetch_all(&self.pool).await.map_err(map_err)?,
        };
        Ok(rows.into_iter().map(|row| row.into()).collect())
    }

    async fn sync_games(&self, games: &[Game]) -> Result<(), RepositoryError> {
        let mut tx = self.pool.begin().await.map_err(map_err)?;

        let upsert_query = "INSERT INTO games (id, name, url, store, description)
                            VALUES (?, ?, ?, ?, ?)
                            ON CONFLICT(id) DO UPDATE SET
                                name = excluded.name,
                                url = excluded.url,
                                store = excluded.store,
                                description = excluded.description";

        for game in games {
            sqlx::query(upsert_query)
                .bind(&game.id)
                .bind(&game.name)
                .bind(&game.url)
                .bind(store_to_str(&game.store))
                .bind(&game.description)
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
        }

        if games.is_empty() {
            sqlx::query("DELETE FROM games")
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
        } else {
            let mut qb = sqlx::QueryBuilder::new("DELETE FROM games WHERE id NOT IN (");
            let mut separated = qb.separated(", ");
            for game in games {
                separated.push_bind(&game.id);
            }
            separated.push_unseparated(")");

            qb.build()
                .execute(&mut *tx)
                .await
                .map_err(map_err)?;
        }

        tx.commit().await.map_err(map_err)?;
        Ok(())
    }
}

