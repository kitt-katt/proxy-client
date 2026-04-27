use crate::error::Result;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Скачивает файл с `url` и проверяет совпадение SHA-256 с `expected_sha256`.
/// Записывает в `dest` только при успешной проверке.
pub async fn download_and_verify(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    expected_sha256: &str,
) -> Result<()> {
    let bytes = client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?;

    let actual = hex::encode(Sha256::digest(&bytes));
    if actual != expected_sha256 {
        return Err(crate::error::AppError::Update(format!(
            "SHA-256 mismatch for {url}: expected {expected_sha256}, got {actual}"
        )));
    }

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(dest, &bytes)?;
    Ok(())
}