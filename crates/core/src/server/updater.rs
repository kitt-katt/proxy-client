use super::{client::DomainPoolClient, types::UpdateManifest};
use crate::{error::Result, rules::updater::download_and_verify};
use std::path::Path;

/// Проверяет обновления и скачивает устаревшие rule-файлы.
/// Возвращает список имён обновлённых правил.
pub async fn apply_updates(
    client: &DomainPoolClient,
    manifest: &UpdateManifest,
    rules_dir: &Path,
) -> Result<Vec<String>> {
    let mut updated = Vec::new();

    for rule in &manifest.rules {
        let dest = rules_dir.join(&rule.name);
        let needs_update = !dest.exists() || {
            let meta_path = rules_dir.join(format!("{}.version", rule.name));
            let current_version = std::fs::read_to_string(&meta_path).unwrap_or_default();
            current_version.trim() != rule.version
        };

        if needs_update {
            tracing::info!("updating rule '{}' → v{}", rule.name, rule.version);
            download_and_verify(&client.inner, &rule.url, &dest, &rule.sha256).await?;

            let meta_path = rules_dir.join(format!("{}.version", rule.name));
            std::fs::write(meta_path, &rule.version)?;
            updated.push(rule.name.clone());
        }
    }

    Ok(updated)
}