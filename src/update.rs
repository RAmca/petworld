//! Проверка обновлений на GitHub.
//!
//! Внешних зависимостей нет, поэтому используем `curl`, если он есть в системе.
//! Любая ошибка сети — не беда: игра просто скажет, что проверить не удалось.

use std::process::{Command, Stdio};

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub latest: String,
    pub url: String,
    pub notes: String,
}

const REPO: &str = "RAmca/petworld";
const USER: &str = "RAmca";

fn curl(url: &str) -> Result<String, String> {
    let out = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "4",
            "-H",
            "Accept: application/vnd.github+json",
            url,
        ])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("curl недоступен: {}", e))?;
    if !out.status.success() {
        return Err("репозиторий с релизами не найден".to_string());
    }
    String::from_utf8(out.stdout).map_err(|e| format!("ответ GitHub: {}", e))
}

fn json_str(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\":", key);
    let pos = body.find(&pat)? + pat.len();
    let rest = body[pos..].trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn version_tuple(v: &str) -> (u32, u32, u32) {
    let clean = v.trim_start_matches('v');
    let mut it = clean.split('.');
    (
        it.next().and_then(|x| x.parse().ok()).unwrap_or(0),
        it.next().and_then(|x| x.parse().ok()).unwrap_or(0),
        it.next()
            .and_then(|x| x.split(['-', '+']).next())
            .and_then(|x| x.parse().ok())
            .unwrap_or(0),
    )
}

/// Вернуть информацию о более новом релизе, `Ok(None)` — обновляться не нужно.
pub fn check() -> Result<Option<UpdateInfo>, String> {
    let current = version_tuple(env!("CARGO_PKG_VERSION"));

    // 1) последний релиз известного репозитория
    if let Ok(body) = curl(&format!(
        "https://api.github.com/repos/{}/releases/latest",
        REPO
    )) {
        if let (Some(tag), Some(url)) = (json_str(&body, "tag_name"), json_str(&body, "html_url")) {
            let latest = version_tuple(&tag);
            if latest > current {
                return Ok(Some(UpdateInfo {
                    latest: tag,
                    url,
                    notes: json_str(&body, "name").unwrap_or_default(),
                }));
            }
            return Ok(None);
        }
    }

    // 2) если релизов нет — ищем репозиторий по имени среди проектов пользователя
    if let Ok(body) = curl(&format!(
        "https://api.github.com/users/{}/repos?per_page=100&sort=updated",
        USER
    )) {
        if let Some(pos) = body.to_lowercase().find("petworld") {
            let slice = &body[pos.saturating_sub(400)..body.len().min(pos + 400)];
            if let Some(full) = json_str(slice, "full_name") {
                if let Ok(tags) = curl(&format!("https://api.github.com/repos/{}/tags", full)) {
                    if let Some(tag) = json_str(&tags, "name") {
                        if version_tuple(&tag) > current {
                            return Ok(Some(UpdateInfo {
                                latest: tag,
                                url: format!("https://github.com/{}", full),
                                notes: "новый тег без релиза".to_string(),
                            }));
                        }
                        return Ok(None);
                    }
                }
            }
        }
    }

    Err(format!(
        "не удалось проверить обновления (curl/сеть/репозиторий {})",
        REPO
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_ordering() {
        assert!(version_tuple("v0.3.0") > version_tuple("0.2.0"));
        assert_eq!(version_tuple("v0.3.0-rc1"), (0, 3, 0));
        assert!(version_tuple("1.0.0") > version_tuple("0.9.9"));
    }

    #[test]
    fn json_extraction() {
        let body = r#"{"tag_name":"v0.3.0","html_url":"https://example.com","name":"Релиз"}"#;
        assert_eq!(json_str(body, "tag_name").as_deref(), Some("v0.3.0"));
        assert_eq!(
            json_str(body, "html_url").as_deref(),
            Some("https://example.com")
        );
    }
}
