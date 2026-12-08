//! Modrinth resource-pack discovery and safe per-instance installation.
use std::collections::HashSet;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use glowstone_core::{GameInstance, GamePlatform};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha1::Sha1;
use sha2::{Digest as _, Sha512};

use crate::store;

const API: &str = "https://api.modrinth.com/v2";
const USER_AGENT: &str = "GlowstoneCL/0.1.0 (https://github.com/q933598-ai/GlowstoneCL)";
const MAX_PACK_BYTES: usize = 512 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct ResourcePackProject {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub author: String,
    pub downloads: u64,
    pub icon_url: Option<String>,
    pub versions: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct InstalledResourcePack {
    pub file_name: String,
    pub title: String,
    pub size: u64,
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct InstalledPackRecord {
    project_id: String,
    title: String,
    file_name: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct InstalledPackManifest {
    packs: Vec<InstalledPackRecord>,
}

#[derive(Debug, Deserialize)]
struct ProjectVersion {
    #[serde(default)]
    version_number: String,
    #[serde(default)]
    version_type: String,
    #[serde(default)]
    game_versions: Vec<String>,
    #[serde(default)]
    files: Vec<VersionFile>,
}

#[derive(Debug, Deserialize)]
struct VersionFile {
    filename: String,
    url: String,
    #[serde(default)]
    primary: bool,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    hashes: std::collections::HashMap<String, String>,
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            let url = attempt.url();
            if attempt.previous().len() >= 5
                || url.scheme() != "https"
                || !url.username().is_empty()
                || url.password().is_some()
                || url.host_str().is_none_or(|host| {
                    host == "localhost"
                        || host.ends_with(".localhost")
                        || host.ends_with(".local")
                        || host == "metadata.google.internal"
                        || host.parse::<std::net::IpAddr>().is_ok()
                })
            {
                attempt.stop()
            } else {
                attempt.follow()
            }
        }))
        .build()
        .map_err(|error| format!("Не удалось создать HTTP-клиент Modrinth: {error}"))
}

fn resourcepacks_directory(instance_id: &str) -> Result<PathBuf, String> {
    Ok(store::instance_directory(instance_id)?.join("resourcepacks"))
}

fn manifest_path(instance_id: &str) -> Result<PathBuf, String> {
    Ok(resourcepacks_directory(instance_id)?.join(".glowstone-resourcepacks.json"))
}

fn read_manifest(instance_id: &str) -> Result<InstalledPackManifest, String> {
    let path = manifest_path(instance_id)?;
    if !path.is_file() {
        return Ok(InstalledPackManifest::default());
    }
    let bytes = std::fs::read(&path)
        .map_err(|error| format!("Не удалось прочитать список ресурс-паков: {error}"))?;
    serde_json::from_slice(&bytes)
        .map_err(|error| format!("Список ресурс-паков повреждён: {error}"))
}

fn save_manifest(instance_id: &str, manifest: &InstalledPackManifest) -> Result<(), String> {
    let path = manifest_path(instance_id)?;
    let parent = path.parent()
        .ok_or_else(|| "Не найден каталог resourcepacks.".to_owned())?;
    std::fs::create_dir_all(parent)
        .map_err(|error| format!("Не удалось создать каталог resourcepacks: {error}"))?;
    let temporary = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(manifest)
        .map_err(|error| format!("Не удалось сериализовать список ресурс-паков: {error}"))?;
    std::fs::write(&temporary, bytes)
        .map_err(|error| format!("Не удалось сохранить список ресурс-паков: {error}"))?;
    std::fs::rename(&temporary, &path)
        .map_err(|error| format!("Не удалось обновить список ресурс-паков: {error}"))
}

fn valid_project_id(value: &str) -> bool {
    (4..=64).contains(&value.len())
        && value.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn safe_archive_name(value: &str) -> Option<&str> {
    let path = Path::new(value);
    let name = path.file_name()?.to_str()?;
    if name != value
        || name.is_empty()
        || name.starts_with('.')
        || !name.to_ascii_lowercase().ends_with(".zip")
        || name.contains('/')
        || name.contains('\\')
        || name.contains('\0')
    {
        return None;
    }
    Some(name)
}

async fn read_response_limited(
    mut response: reqwest::Response,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    if response.content_length().is_some_and(|size| size > max_bytes as u64) {
        return Err("Ресурс-пак превышает допустимый размер 512 MiB.".to_owned());
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await
        .map_err(|error| format!("Не удалось загрузить ресурс-пак: {error}"))?
    {
        if bytes.len().saturating_add(chunk.len()) > max_bytes {
            return Err("Ресурс-пак превышает допустимый размер 512 MiB.".to_owned());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

/// Search only Modrinth projects whose project_type is resourcepack.
pub async fn search(
    instance: GameInstance,
    query: String,
) -> Result<Vec<ResourcePackProject>, String> {
    if instance.platform != GamePlatform::Java {
        return Err("Ресурс-паки Modrinth доступны для сборок Minecraft Java.".to_owned());
    }
    let http = http_client()?;
    let facets = serde_json::json!([["project_type:resourcepack"]]).to_string();
    let mut url = reqwest::Url::parse(&format!("{API}/search"))
        .map_err(|error| format!("Некорректный URL поиска Modrinth: {error}"))?;
    url.query_pairs_mut()
        .append_pair("query", query.trim())
        .append_pair("facets", &facets)
        .append_pair("limit", "24")
        .append_pair("index", "relevance");

    let response = http.get(url).send().await
        .map_err(|error| format!("Не удалось обратиться к Modrinth: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Modrinth вернул ошибку поиска ресурс-паков: {error}"))?
        .json::<Value>().await
        .map_err(|error| format!("Ответ Modrinth повреждён: {error}"))?;
    let hits = response["hits"].as_array()
        .ok_or_else(|| "Modrinth не вернул список ресурс-паков.".to_owned())?;

    Ok(hits.iter().filter_map(|item| {
        if item["project_type"].as_str() != Some("resourcepack") {
            return None;
        }
        Some(ResourcePackProject {
            project_id: item["project_id"].as_str()?.to_owned(),
            slug: item["slug"].as_str().unwrap_or_default().to_owned(),
            title: item["title"].as_str().unwrap_or("Resource Pack").to_owned(),
            description: item["description"].as_str().unwrap_or_default().to_owned(),
            author: item["author"].as_str().unwrap_or("Modrinth").to_owned(),
            downloads: item["downloads"].as_u64().unwrap_or_default(),
            icon_url: item["icon_url"].as_str().map(str::to_owned),
            versions: item["versions"].as_array()
                .map(|items| items.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
                .unwrap_or_default(),
        })
    }).collect())
}

async fn compatible_version(
    http: &reqwest::Client,
    game_version: &str,
    project_id: &str,
) -> Result<ProjectVersion, String> {
    let versions_url = reqwest::Url::parse(&format!("{API}/project/{project_id}/version"))
        .map_err(|error| format!("Некорректный URL версий ресурс-пака: {error}"))?;
    let mut versions_url = versions_url;
    versions_url.query_pairs_mut()
        .append_pair("game_versions", &serde_json::json!([game_version]).to_string());

    let versions = http.get(versions_url).send().await
        .map_err(|error| format!("Не удалось получить версии ресурс-пака: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Modrinth не вернул совместимые версии: {error}"))?
        .json::<Vec<ProjectVersion>>().await
        .map_err(|error| format!("Список версий ресурс-пака повреждён: {error}"))?;

    versions.into_iter()
        .find(|version| {
            version.game_versions.iter().any(|value| value == game_version)
                && version.files.iter().any(|file| file.filename.to_ascii_lowercase().ends_with(".zip"))
        })
        .ok_or_else(|| format!(
            "Для ресурс-пака нет ZIP-версии, совместимой с Minecraft {}.",
            game_version
        ))
}

pub async fn install(
    instance: GameInstance,
    project_id: String,
    project_name: String,
) -> Result<InstalledResourcePack, String> {
    if instance.platform != GamePlatform::Java {
        return Err("Ресурс-паки Modrinth можно установить только в Minecraft Java.".to_owned());
    }
    if !valid_project_id(&project_id) {
        return Err("Некорректный ID ресурс-пака Modrinth.".to_owned());
    }

    let mut manifest = read_manifest(&instance.id.0)?;
    let http = http_client()?;
    let version = compatible_version(&http, &instance.game_version, &project_id).await?;
    let file = version.files.iter()
        .find(|file| file.primary && file.filename.to_ascii_lowercase().ends_with(".zip"))
        .or_else(|| version.files.iter().find(|file| file.filename.to_ascii_lowercase().ends_with(".zip")))
        .ok_or_else(|| "У выбранной версии нет ZIP-файла ресурс-пака.".to_owned())?;

    let original_name = safe_archive_name(&file.filename)
        .ok_or_else(|| "Modrinth вернул небезопасное имя ZIP-файла.".to_owned())?;
    if file.size == 0 || file.size > MAX_PACK_BYTES as u64 {
        return Err("Размер ресурс-пака пустой или превышает 512 MiB.".to_owned());
    }
    let url = reqwest::Url::parse(&file.url)
        .map_err(|error| format!("Некорректная ссылка на ресурс-пак: {error}"))?;
    if url.scheme() != "https" || url.host_str() != Some("cdn.modrinth.com") {
        return Err("Загрузка остановлена: Modrinth вернул ссылку не на свой HTTPS CDN.".to_owned());
    }

    let response = http.get(url).send().await
        .map_err(|error| format!("Не удалось скачать ресурс-пак: {error}"))?
        .error_for_status()
        .map_err(|error| format!("CDN Modrinth не отдал ресурс-пак: {error}"))?;
    let bytes = read_response_limited(response, MAX_PACK_BYTES).await?;
    if bytes.len() as u64 != file.size {
        return Err(format!(
            "Размер ZIP не совпадает с данными Modrinth: ожидалось {} байт, получено {}.",
            file.size, bytes.len()
        ));
    }

    let valid_hash = if let Some(expected) = file.hashes.get("sha512") {
        hex(&Sha512::digest(&bytes)) == expected.to_ascii_lowercase()
    } else if let Some(expected) = file.hashes.get("sha1") {
        hex(&Sha1::digest(&bytes)) == expected.to_ascii_lowercase()
    } else {
        return Err("Modrinth не предоставил SHA-1 или SHA-512 для проверки ZIP.".to_owned());
    };
    if !valid_hash {
        return Err("Контрольная сумма ресурс-пака не совпала. ZIP не установлен.".to_owned());
    }

    // Reject arbitrary ZIPs: a resource pack must carry pack.mcmeta at its root.
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes.as_slice()))
        .map_err(|error| format!("Ресурс-пак не является корректным ZIP: {error}"))?;
    archive.by_name("pack.mcmeta")
        .map_err(|_| "В ZIP отсутствует корневой pack.mcmeta — это не ресурс-пак Minecraft.".to_owned())?;

    let directory = resourcepacks_directory(&instance.id.0)?;
    tokio::fs::create_dir_all(&directory).await
        .map_err(|error| format!("Не удалось создать папку resourcepacks: {error}"))?;

    let mut file_name = format!("{project_id}-{original_name}");
    let mut target = directory.join(&file_name);
    let mut suffix = 1_u32;
    while target.exists() {
        file_name = format!("{project_id}-{suffix}-{original_name}");
        target = directory.join(&file_name);
        suffix += 1;
    }

    let temporary = directory.join(format!(".{file_name}.part"));
    tokio::fs::write(&temporary, &bytes).await
        .map_err(|error| format!("Не удалось сохранить ресурс-пак: {error}"))?;
    tokio::fs::rename(&temporary, &target).await
        .map_err(|error| format!("Не удалось завершить установку ресурс-пака: {error}"))?;

    let previous_files: Vec<String> = manifest.packs.iter()
        .filter(|item| item.project_id == project_id)
        .map(|item| item.file_name.clone())
        .filter(|name| name != &file_name)
        .collect();
    manifest.packs.retain(|item| item.project_id != project_id);
    manifest.packs.push(InstalledPackRecord {
        project_id: project_id.clone(),
        title: project_name.clone(),
        file_name: file_name.clone(),
    });
    if let Err(error) = save_manifest(&instance.id.0, &manifest) {
        let _ = tokio::fs::remove_file(&target).await;
        return Err(error);
    }
    for old_name in previous_files {
        if let Some(old_name) = safe_archive_name(&old_name) {
            let old_path = directory.join(old_name);
            if let Ok(metadata) = std::fs::symlink_metadata(&old_path) {
                if metadata.is_file() && !metadata.file_type().is_symlink() {
                    let _ = tokio::fs::remove_file(old_path).await;
                }
            }
        }
    }

    Ok(InstalledResourcePack {
        file_name,
        title: project_name,
        size: bytes.len() as u64,
        project_id: Some(project_id),
    })
}

pub fn installed(instance_id: &str) -> Result<Vec<InstalledResourcePack>, String> {
    let directory = resourcepacks_directory(instance_id)?;
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("Не удалось открыть папку resourcepacks: {error}"))?;

    let manifest = read_manifest(instance_id)?;
    let mut tracked = HashSet::new();
    let mut result = Vec::new();
    for item in manifest.packs {
        if !valid_project_id(&item.project_id) || safe_archive_name(&item.file_name).is_none() {
            continue;
        }
        let path = directory.join(&item.file_name);
        let Ok(metadata) = std::fs::symlink_metadata(&path) else { continue };
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            continue;
        }
        tracked.insert(item.file_name.clone());
        result.push(InstalledResourcePack {
            file_name: item.file_name,
            title: item.title,
            size: metadata.len(),
            project_id: Some(item.project_id),
        });
    }

    // Also show ZIPs copied into resourcepacks manually or by another launcher.
    for entry in std::fs::read_dir(&directory)
        .map_err(|error| format!("Не удалось прочитать папку resourcepacks: {error}"))?
    {
        let entry = entry.map_err(|error| format!("Не удалось прочитать ресурс-пак: {error}"))?;
        let path = entry.path();
        let file_name = entry.file_name().to_string_lossy().into_owned();
        if tracked.contains(&file_name) || safe_archive_name(&file_name).is_none() {
            continue;
        }
        let metadata = std::fs::symlink_metadata(&path)
            .map_err(|error| format!("Не удалось прочитать свойства ресурс-пака: {error}"))?;
        if metadata.file_type().is_symlink() || !metadata.is_file() {
            continue;
        }
        result.push(InstalledResourcePack {
            title: path.file_stem().and_then(|value| value.to_str())
                .unwrap_or("Resource Pack").to_owned(),
            file_name,
            size: metadata.len(),
            project_id: None,
        });
    }

    result.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok(result)
}

pub fn remove(instance_id: &str, file_name: &str) -> Result<(), String> {
    let file_name = safe_archive_name(file_name)
        .ok_or_else(|| "Недопустимое имя ZIP-файла.".to_owned())?;
    let path = resourcepacks_directory(instance_id)?.join(file_name);
    let mut manifest = read_manifest(instance_id)?;
    let metadata = std::fs::symlink_metadata(&path)
        .map_err(|error| format!("Не удалось найти ресурс-пак: {error}"))?;
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("Удалять можно только обычные ZIP-файлы из resourcepacks.".to_owned());
    }
    std::fs::remove_file(&path)
        .map_err(|error| format!("Не удалось удалить ресурс-пак: {error}"))?;
    manifest.packs.retain(|item| item.file_name != file_name);
    save_manifest(instance_id, &manifest)
}

fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_paths_and_non_zip_filenames() {
        assert_eq!(safe_archive_name("texture-pack.zip"), Some("texture-pack.zip"));
        assert!(safe_archive_name("../texture-pack.zip").is_none());
        assert!(safe_archive_name("folder/texture-pack.zip").is_none());
        assert!(safe_archive_name("texture-pack.jar").is_none());
    }

    #[test]
    fn validates_modrinth_project_ids() {
        assert!(valid_project_id("ABCD1234"));
        assert!(!valid_project_id("../packs"));
        assert!(!valid_project_id("abc"));
    }
}
