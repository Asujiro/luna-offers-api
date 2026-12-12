use db::repositories::GameRepository;
use db::sqlite::SqliteGameRepository;
use models::{Game, Store};
use playwright_rs::api::LaunchOptions;
use playwright_rs::Playwright;

fn extract_id(href: &str) -> String {
    let without_query = href.split('?').next().unwrap_or(href);
    without_query
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(without_query)
        .to_string()
}

fn build_full_url(page_url: &str, href: &str) -> String {
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }

    let base = page_url
        .split_once("://")
        .and_then(|(scheme, rest)| {
            rest.split('/')
                .next()
                .map(|host| format!("{scheme}://{host}"))
        })
        .unwrap_or_else(|| "https://luna.amazon.com".to_string());

    format!("{base}{href}")
}

fn detect_store(text: &str) -> Store {
    let lower = text.to_lowercase();
    if lower.contains("epic games") || lower.contains("epic") {
        Store::Epic
    } else if lower.contains("gog.com") || lower.contains("gog") {
        Store::Gog
    } else if lower.contains("amazon games") || lower.contains("luna") {
        Store::Luna
    } else if lower.contains("ubisoft") {
        Store::Ubisoft
    } else if lower.contains("ea app")
        || lower.contains("electronic arts")
        || lower.contains("origin")
    {
        Store::Ea
    } else {
        Store::Other
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let playwright = Playwright::launch().await?;
    let options = LaunchOptions::default()
        .headless(true)
        .args(vec![
            "--disable-restore-session-state".to_string(),
            "--disable-blink-features=AutomationControlled".to_string(),
            "--disable-dev-shm-usage".to_string(),
            "--disable-gpu".to_string(),
        ]);

    let browser = playwright.chromium().launch_with_options(options).await?;
    let page = browser.new_page().await?;

    let claims_url = "https://luna.amazon.com/claims/home";
    page.goto(claims_url, None).await?;

    let offer_btn = page.locator("button[data-a-target='offer-filter-button-Game']");
    if let Err(e) = offer_btn.first().click(None).await {
        eprintln!("Failed to click filter button: {e}");
    }

    let cards =
        page.locator("div[data-a-target='offer-list-FGWP_FULL'] .offer-list__content__grid > .tw-block");

    let count = cards.count().await?;
    println!("Found {count} game offers");

    let current_page_url = page.url();
    let mut discovered: Vec<(String, String)> = Vec::with_capacity(count);

    for i in 0..count {
        let card = cards.nth(i as i32);

        let title = card.locator("h3").first().inner_text().await?;
        if let Some(href) = card.locator("a").first().get_attribute("href").await? {
            let full_url = build_full_url(&current_page_url, &href);
            discovered.push((title.trim().to_string(), full_url));
        }
    }

    let mut games: Vec<Game> = Vec::with_capacity(discovered.len());

    for (title, game_url) in discovered {
        println!("Fetching details for '{title}'");

        if let Err(e) = page.goto(&game_url, None).await {
            eprintln!("Failed to open '{game_url}': {e}");
            continue;
        }

        let desc_locator =
            page.locator("div[data-a-target='DescriptionItemDetailsTitle'] p");

        let description = match desc_locator.first().get_attribute("title").await {
            Ok(Some(text)) if !text.trim().is_empty() => Some(text.trim().to_string()),
            _ => desc_locator
                .first()
                .inner_text()
                .await
                .ok()
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty()),
        };

        let store = description
            .as_deref()
            .map(detect_store)
            .unwrap_or(Store::Other);

        let id = extract_id(&game_url);

        games.push(Game {
            id,
            name: title,
            url: game_url,
            store,
            description,
        });
    }

    browser.close().await?;

    if games.is_empty() {
        println!("No games found, skipping database update.");
        return Ok(());
    }

    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:luna.db".to_string());
    let repo = SqliteGameRepository::connect(&database_url)
        .await
        .map_err(|e| format!("Database connection failed: {e:?}"))?;

    repo.sync_games(&games)
        .await
        .map_err(|e| format!("Database sync failed: {e:?}"))?;

    println!("Synced {} games to {database_url}", games.len());

    Ok(())
}
