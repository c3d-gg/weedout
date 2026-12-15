use reqwest::blocking::Client;
use std::time::Duration;
use tauri::Manager;
use weedout::{Update, UpdateError};

const API: &str = "https://api.github.com/repos/c3d-gg/weedout/releases/latest";
type Result<T> = std::result::Result<T, UpdateError>;

fn client() -> Result<Client> {
    Client::builder()
        .https_only(true)
        .user_agent(concat!("Weedout/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|_| UpdateError::Client)
}

fn latest(client: &Client) -> Result<Option<Update>> {
    Update::current(|| {
        client
            .get(API)
            .timeout(Duration::from_secs(20))
            .send()
            .map_err(|_| UpdateError::Offline)?
            .error_for_status()
            .map_err(|_| UpdateError::Service)
    })
}

#[tauri::command]
pub async fn check_update() -> Result<Option<String>> {
    tauri::async_runtime::spawn_blocking(|| {
        Ok(latest(&client()?)?.map(|update| update.version().to_string()))
    })
    .await
    .map_err(|_| UpdateError::Check)?
}

#[tauri::command]
pub async fn download_update(app: tauri::AppHandle, version: String) -> Result<String> {
    let dir = app.path().download_dir().map_err(|_| UpdateError::Write)?;
    tauri::async_runtime::spawn_blocking(move || {
        let client = client()?;
        // Never accept URLs, hashes or filesystem paths from the WebView.
        let update = latest(&client)?.ok_or(UpdateError::Changed)?;
        let latest = update.version();
        if latest.to_string() != version {
            return Err(UpdateError::Changed);
        }
        let url = format!(
            "https://github.com/c3d-gg/weedout/releases/download/v{latest}/{}",
            update.name()
        );
        update.save(&dir, || {
            client
                .get(url)
                .send()
                .map_err(|_| UpdateError::Offline)?
                .error_for_status()
                .map_err(|_| UpdateError::Service)
        })?;
        Ok(update.name().to_owned())
    })
    .await
    .map_err(|_| UpdateError::Download)?
}
