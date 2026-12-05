//! Alternative OpenJDK runtime discovery, download and installation.
//!
//! Packages are discovered through the Foojay Disco API, downloaded from the
//! provider's direct HTTPS URL, verified against the provider checksum and
//! extracted into an isolated GlowstoneCL-managed directory.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::net::IpAddr;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use flate2::read::GzDecoder;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use crate::game::{self, LaunchLog};
use crate::store::JavaRuntimeSource;

const DISCO_API: &str = "https://api.foojay.io/disco/v3.0";
const MOJANG_MANIFEST: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const MAX_METADATA_BYTES: usize = 16 * 1024 * 1024;
const MAX_ARCHIVE_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_EXTRACTED_BYTES: u64 = 4 * 1024 * 1024 * 1024;
const MAX_FILE_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_ARCHIVE_ENTRIES: usize = 100_000;

#[derive(Debug)]
struct PackageCandidate {
    id: String,
    filename: String,
    archive_type: String,
    java_version: String,
    size: u64,
}

#[derive(Debug)]
struct PackageDetails {
    download_url: reqwest::Url,
    checksum: String,
    checksum_type: String,
}

fn provider_id(source: JavaRuntimeSource) -> Result<&'static str, String> {
    match source {
        JavaRuntimeSource::Temurin => Ok("temurin"),
        JavaRuntimeSource::Zulu => Ok("zulu"),
        JavaRuntimeSource::Corretto => Ok("corretto"),
        JavaRuntimeSource::Liberica => Ok("liberica"),
        JavaRuntimeSource::Microsoft => Ok("microsoft"),
        JavaRuntimeSource::Mojang => Err(
            "Для Mojang runtime не требуется отдельная установка: его управляет CrustCore."
                .to_owned(),
        ),
        JavaRuntimeSource::Custom => Err(
            "Для пользовательской Java укажи локальный путь к executable.".to_owned(),
        ),
    }
}

fn provider_label(source: JavaRuntimeSource) -> &'static str {
    match source {
        JavaRuntimeSource::Temurin => "Eclipse Temurin (Adoptium)",
        JavaRuntimeSource::Zulu => "Azul Zulu",
        JavaRuntimeSource::Corretto => "Amazon Corretto",
        JavaRuntimeSource::Liberica => "BellSoft Liberica",
        JavaRuntimeSource::Microsoft => "Microsoft Build of OpenJDK",
        JavaRuntimeSource::Mojang => "Mojang",
        JavaRuntimeSource::Custom => "Пользовательская Java",
    }
}

fn safe_https_url(url: &reqwest::Url) -> bool {
    if url.scheme() != "https" || !url.username().is_empty() || url.password().is_some() {
        return false;
    }

    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host.to_ascii_lowercase();

    if host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host == "metadata.google.internal"
    {
        return false;
    }

    if let Ok(ip) = host.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(ip) => {
                !ip.is_private()
                    && !ip.is_loopback()
                    && !ip.is_link_local()
                    && !ip.is_broadcast()
                    && !ip.is_unspecified()
            }
            IpAddr::V6(ip) => {
                !ip.is_loopback()
                    && !ip.is_unique_local()
                    && !ip.is_unicast_link_local()
                    && !ip.is_unspecified()
            }
        };
    }

    true
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("GlowstoneCL/0.1.0 (https://github.com/q933598-ai/GlowstoneCL)")
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(20 * 60))
        .redirect(reqwest::redirect::Policy::custom(|attempt| {
            if attempt.previous().len() >= 5 || !safe_https_url(attempt.url()) {
                attempt.stop()
            } else {
                attempt.follow()
            }
        }))
        .build()
        .map_err(|error| format!("Не удалось создать HTTP-клиент Java runtime: {error}"))
}

async fn read_bounded_response(
    mut response: reqwest::Response,
    max_bytes: usize,
    label: &str,
) -> Result<Vec<u8>, String> {
    if response
        .content_length()
        .is_some_and(|size| size > max_bytes as u64)
    {
        return Err(format!("{label} превышает допустимый размер."));
    }

    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("Не удалось получить {label}: {error}"))?
    {
        if bytes.len().saturating_add(chunk.len()) > max_bytes {
            return Err(format!("{label} превышает допустимый размер."));
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}

async fn fetch_json_cached(
    client: &reqwest::Client,
    url: &str,
    cache_path: &Path,
    label: &str,
) -> Result<Value, String> {
    let network_result = async {
        let parsed = reqwest::Url::parse(url)
            .map_err(|error| format!("Некорректный URL {label}: {error}"))?;
        if !safe_https_url(&parsed) {
            return Err(format!("URL {label} не прошёл проверку HTTPS."));
        }

        let response = client
            .get(parsed)
            .send()
            .await
            .map_err(|error| format!("Не удалось загрузить {label}: {error}"))?
            .error_for_status()
            .map_err(|error| format!("Сервер {label} вернул ошибку: {error}"))?;

        let bytes = read_bounded_response(response, MAX_METADATA_BYTES, label).await?;
        serde_json::from_slice::<Value>(&bytes)
            .map_err(|error| format!("Ответ {label} повреждён: {error}"))
    }
    .await;

    match network_result {
        Ok(value) => {
            if let Some(parent) = cache_path.parent() {
                let _ = tokio::fs::create_dir_all(parent).await;
            }
            if let Ok(bytes) = serde_json::to_vec(&value) {
                let _ = tokio::fs::write(cache_path, bytes).await;
            }
            Ok(value)
        }
        Err(network_error) => {
            let bytes = tokio::fs::read(cache_path).await.map_err(|_| {
                format!("{network_error} Локальной копии метаданных пока нет.")
            })?;
            serde_json::from_slice(&bytes)
                .map_err(|error| format!("Локальный кеш {label} повреждён: {error}"))
        }
    }
}

fn safe_version_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 80
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b'+'))
}

fn legacy_java_major(version: &str) -> u64 {
    if version.starts_with("1.17") {
        16
    } else if version.starts_with("1.18") || version.starts_with("1.19") {
        17
    } else if let Some(patch) = version.strip_prefix("1.20.") {
        if patch.split(['-', '+']).next().and_then(|value| value.parse::<u32>().ok()).is_some_and(|patch| patch >= 5) {
            21
        } else {
            17
        }
    } else if version.starts_with("1.21") || version.starts_with("1.22") {
        21
    } else if version.starts_with("26.") {
        25
    } else {
        8
    }
}

async fn required_java_major(
    client: &reqwest::Client,
    version: &str,
    data_root: &Path,
) -> Result<(String, u64), String> {
    let catalog_dir = data_root.join("version-catalog");
    tokio::fs::create_dir_all(&catalog_dir)
        .await
        .map_err(|error| format!("Не удалось создать кеш версий Minecraft: {error}"))?;

    let manifest = fetch_json_cached(
        client,
        MOJANG_MANIFEST,
        &catalog_dir.join("minecraft-java.json"),
        "список версий Minecraft",
    )
    .await?;

    let selected_id = match version.trim().to_ascii_lowercase().as_str() {
        "stable" | "latest" | "release" | "latest_release" => manifest["latest"]["release"]
            .as_str()
            .ok_or_else(|| "В манифесте Mojang отсутствует последний релиз.".to_owned())?,
        "snapshot" | "latest snapshot" | "latest_snapshot" => manifest["latest"]["snapshot"]
            .as_str()
            .ok_or_else(|| "В манифесте Mojang отсутствует последний snapshot.".to_owned())?,
        _ => version.trim(),
    }
    .to_owned();

    if !safe_version_id(&selected_id) {
        return Err("Идентификатор версии Minecraft содержит недопустимые символы.".to_owned());
    }

    let entry = manifest["versions"]
        .as_array()
        .and_then(|versions| {
            versions
                .iter()
                .find(|entry| entry["id"].as_str() == Some(&selected_id))
        })
        .ok_or_else(|| format!("Mojang не нашёл версию Minecraft {selected_id}."))?;

    let metadata_url = entry["url"]
        .as_str()
        .ok_or_else(|| format!("Для Minecraft {selected_id} отсутствует URL метаданных."))?;
    let parsed_url = reqwest::Url::parse(metadata_url)
        .map_err(|error| format!("Некорректный URL метаданных Minecraft: {error}"))?;
    let host = parsed_url.host_str().unwrap_or_default().to_ascii_lowercase();
    if !safe_https_url(&parsed_url)
        || !(host.ends_with(".mojang.com") || host.ends_with(".minecraft.net"))
    {
        return Err("Манифест Mojang вернул недоверенный URL версии Minecraft.".to_owned());
    }

    let version_json = fetch_json_cached(
        client,
        metadata_url,
        &catalog_dir.join(format!("java-{selected_id}.json")),
        &format!("метаданные Minecraft {selected_id}"),
    )
    .await?;

    let major = version_json["javaVersion"]["majorVersion"]
        .as_u64()
        .unwrap_or_else(|| legacy_java_major(&selected_id));

    if !(8..=99).contains(&major) {
        return Err(format!("Mojang указал неподдерживаемую версию Java {major}."));
    }

    Ok((selected_id, major))
}

#[derive(Debug)]
struct TargetPlatform {
    os: &'static str,
    architecture: &'static str,
    archive_type: &'static str,
    libc_type: Option<&'static str>,
}

fn target_platform() -> Result<TargetPlatform, String> {
    let architecture = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "aarch64",
        "x86" => "x86",
        other => {
            return Err(format!(
                "Альтернативные Java runtime пока не публикуются для архитектуры {other}."
            ));
        }
    };

    let (os, archive_type) = match std::env::consts::OS {
        "linux" => ("linux", "tar.gz"),
        "windows" => ("windows", "zip"),
        "macos" => ("macos", "tar.gz"),
        other => {
            return Err(format!(
                "Альтернативные Java runtime пока не настроены для ОС {other}."
            ));
        }
    };

    let libc_type = if os == "linux" {
        if cfg!(target_env = "musl") {
            Some("musl")
        } else {
            Some("glibc")
        }
    } else {
        None
    };

    Ok(TargetPlatform {
        os,
        architecture,
        archive_type,
        libc_type,
    })
}

async fn discover_package(
    client: &reqwest::Client,
    distro: &str,
    major: u64,
    platform: &TargetPlatform,
) -> Result<PackageCandidate, String> {
    let mut url = reqwest::Url::parse(&format!("{DISCO_API}/packages/jdks"))
        .map_err(|error| format!("Некорректный адрес Foojay Disco API: {error}"))?;

    {
        let mut query = url.query_pairs_mut();
        query
            .append_pair("distro", distro)
            .append_pair("version", &major.to_string())
            .append_pair("operating_system", platform.os)
            .append_pair("architecture", platform.architecture)
            .append_pair("archive_type", platform.archive_type)
            .append_pair("package_type", "jdk")
            .append_pair("release_status", "ga")
            .append_pair("latest", "per_distro")
            .append_pair("directly_downloadable", "true");
        if let Some(libc_type) = platform.libc_type {
            query.append_pair("libc_type", libc_type);
        }
    }

    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("Не удалось найти Java {major} от {distro}: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Foojay не нашёл Java {major} от {distro}: {error}"))?;

    let value: Value = serde_json::from_slice(
        &read_bounded_response(response, MAX_METADATA_BYTES, "список Java runtime").await?,
    )
    .map_err(|error| format!("Foojay вернул повреждённый список Java runtime: {error}"))?;

    let results = value["result"]
        .as_array()
        .ok_or_else(|| "Foojay не вернул список Java runtime.".to_owned())?;

    let candidate = results
        .iter()
        .find(|item| {
            item["id"].as_str().is_some_and(|id| !id.is_empty())
                && item["distribution"].as_str() == Some(distro)
                && item["package_type"].as_str() == Some("jdk")
                && item["directly_downloadable"].as_bool().unwrap_or(false)
                && item["archive_type"].as_str() == Some(platform.archive_type)
                && item["major_version"].as_u64() == Some(major)
        })
        .ok_or_else(|| {
            format!(
                "Для {} / Java {major} / {} {} не нашлось готового архива. Выбери другой runtime или установи Java вручную.",
                distro, platform.os, platform.architecture
            )
        })?;

    let id = candidate["id"]
        .as_str()
        .ok_or_else(|| "У пакета Foojay отсутствует ID.".to_owned())?
        .to_owned();
    let filename = candidate["filename"]
        .as_str()
        .unwrap_or("java-runtime")
        .to_owned();
    let archive_type = candidate["archive_type"]
        .as_str()
        .unwrap_or(platform.archive_type)
        .to_owned();
    let java_version = candidate["java_version"]
        .as_str()
        .unwrap_or("")
        .to_owned();
    let size = candidate["size"].as_u64().unwrap_or(0);

    if size > MAX_ARCHIVE_BYTES {
        return Err(format!(
            "Архив Java {major} превышает лимит загрузки 1 GiB."
        ));
    }

    Ok(PackageCandidate {
        id,
        filename,
        archive_type,
        java_version,
        size,
    })
}

async fn package_details(
    client: &reqwest::Client,
    package: &PackageCandidate,
) -> Result<PackageDetails, String> {
    let url = format!("{DISCO_API}/ids/{}", package.id);
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|error| format!("Не удалось получить ссылку Java runtime: {error}"))?
        .error_for_status()
        .map_err(|error| format!("Foojay не вернул сведения о Java runtime: {error}"))?;

    let value: Value = serde_json::from_slice(
        &read_bounded_response(response, MAX_METADATA_BYTES, "сведения Java runtime").await?,
    )
    .map_err(|error| format!("Сведения Java runtime повреждены: {error}"))?;

    let item = value["result"]
        .as_array()
        .and_then(|items| items.first())
        .ok_or_else(|| "Foojay не вернул детали пакета Java.".to_owned())?;

    let download_url = item["direct_download_uri"]
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Foojay не предоставил прямую ссылку на архив Java.".to_owned())?;
    let download_url = reqwest::Url::parse(download_url)
        .map_err(|error| format!("Foojay вернул некорректную ссылку: {error}"))?;
    if !safe_https_url(&download_url) {
        return Err("Ссылка на Java runtime не прошла проверку HTTPS.".to_owned());
    }

    let checksum = item["checksum"]
        .as_str()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Foojay не предоставил контрольную сумму архива Java.".to_owned())?
        .to_ascii_lowercase();
    let checksum_type = item["checksum_type"]
        .as_str()
        .unwrap_or("")
        .to_ascii_lowercase();

    if checksum_type != "sha256" || checksum.len() != 64 {
        return Err(format!(
            "Пакет Java вернул неподдерживаемую контрольную сумму ({checksum_type}); установка остановлена."
        ));
    }

    Ok(PackageDetails {
        download_url,
        checksum,
        checksum_type,
    })
}

async fn download_archive(
    client: &reqwest::Client,
    package: &PackageCandidate,
    details: &PackageDetails,
    archive_path: &Path,
) -> Result<(), String> {
    let response = client
        .get(details.download_url.clone())
        .send()
        .await
        .map_err(|error| format!("Не удалось скачать {}: {error}", package.filename))?
        .error_for_status()
        .map_err(|error| format!("Поставщик не отдал {}: {error}", package.filename))?;

    if response
        .content_length()
        .is_some_and(|size| size > MAX_ARCHIVE_BYTES)
    {
        return Err("Архив Java превышает лимит загрузки 1 GiB.".to_owned());
    }

    let mut output = tokio::fs::File::create(archive_path)
        .await
        .map_err(|error| format!("Не удалось создать временный архив Java: {error}"))?;
    let mut hasher = Sha256::new();
    let mut total = 0u64;

    let mut response = response;
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("Загрузка Java прервалась: {error}"))?
    {
        total = total.saturating_add(chunk.len() as u64);
        if total > MAX_ARCHIVE_BYTES {
            return Err("Архив Java превысил лимит 1 GiB во время загрузки.".to_owned());
        }
        hasher.update(&chunk);
        output
            .write_all(&chunk)
            .await
            .map_err(|error| format!("Не удалось записать архив Java: {error}"))?;
    }

    output
        .flush()
        .await
        .map_err(|error| format!("Не удалось завершить запись архива Java: {error}"))?;

    if package.size > 0 && total != package.size {
        return Err(format!(
            "Размер архива Java не совпал с Foojay: ожидалось {}, получено {total}.",
            package.size
        ));
    }

    let actual = hex(&hasher.finalize());
    if actual != details.checksum {
        return Err(format!(
            "SHA-256 архива Java не совпал ({actual}). Архив не будет распакован."
        ));
    }

    Ok(())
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

fn safe_archive_path(raw: &str) -> Result<PathBuf, String> {
    if raw.is_empty()
        || raw.contains('\\')
        || raw.contains('\0')
        || raw.as_bytes().get(1) == Some(&b':')
    {
        return Err("Архив Java содержит небезопасный путь.".to_owned());
    }
    let path = Path::new(raw);
    if path.is_absolute() {
        return Err("Архив Java содержит абсолютный путь.".to_owned());
    }

    let mut safe = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Normal(value) => safe.push(value),
            Component::CurDir => {}
            _ => return Err("Архив Java содержит путь за пределами каталога.".to_owned()),
        }
    }

    if safe.as_os_str().is_empty() {
        return Err("Архив Java содержит пустой путь.".to_owned());
    }
    Ok(safe)
}

fn safe_symlink_target(link_path: &Path, raw_target: &str) -> Result<PathBuf, String> {
    if raw_target.is_empty()
        || raw_target.contains('\\')
        || raw_target.contains('\0')
        || raw_target.as_bytes().get(1) == Some(&b':')
    {
        return Err("Архив Java содержит небезопасную символическую ссылку.".to_owned());
    }
    let target = Path::new(raw_target);
    if target.is_absolute() {
        return Err("Архив Java содержит абсолютную символическую ссылку.".to_owned());
    }

    let mut components: Vec<std::ffi::OsString> = link_path
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => Some(value.to_os_string()),
            _ => None,
        })
        .collect();

    for component in target.components() {
        match component {
            Component::Normal(value) => components.push(value.to_os_string()),
            Component::CurDir => {}
            Component::ParentDir => {
                if components.pop().is_none() {
                    return Err("Символическая ссылка Java выходит за пределы runtime.".to_owned());
                }
            }
            _ => return Err("Архив Java содержит небезопасную символическую ссылку.".to_owned()),
        }
    }

    let mut normalized = PathBuf::new();
    for component in components {
        normalized.push(component);
    }
    Ok(normalized)
}

fn confined_target(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    let canonical_root = root
        .canonicalize()
        .map_err(|error| format!("Не удалось проверить каталог Java runtime: {error}"))?;
    let lexical_target = canonical_root.join(relative);
    let parent = lexical_target
        .parent()
        .ok_or_else(|| "У файла Java runtime отсутствует родительский каталог.".to_owned())?;

    fs::create_dir_all(parent)
        .map_err(|error| format!("Не удалось создать каталог Java runtime: {error}"))?;
    let canonical_parent = parent
        .canonicalize()
        .map_err(|error| format!("Не удалось проверить путь Java runtime: {error}"))?;

    if !canonical_parent.starts_with(&canonical_root) {
        return Err("Распаковка Java пытается выйти за пределы каталога runtime.".to_owned());
    }

    let filename = lexical_target
        .file_name()
        .ok_or_else(|| "У файла Java runtime отсутствует имя.".to_owned())?;
    let target = canonical_parent.join(filename);

    if fs::symlink_metadata(&target)
        .is_ok_and(|metadata| metadata.file_type().is_symlink())
    {
        return Err("Архив Java не может заменять символическую ссылку.".to_owned());
    }

    Ok(target)
}

fn set_extracted_permissions(path: &Path, mode: u32) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode & 0o777))
            .map_err(|error| format!("Не удалось установить права Java runtime: {error}"))?;
    }
    #[cfg(not(unix))]
    {
        let _ = (path, mode);
    }
    Ok(())
}

fn create_internal_symlink(
    root: &Path,
    relative: &Path,
    raw_target: &str,
) -> Result<(), String> {
    let _normalized = safe_symlink_target(relative, raw_target)?;
    let link_path = confined_target(root, relative)?;
    if link_path.exists() || fs::symlink_metadata(&link_path).is_ok() {
        return Err("Архив Java содержит повторяющийся путь.".to_owned());
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        symlink(Path::new(raw_target), link_path)
            .map_err(|error| format!("Не удалось создать ссылку Java runtime: {error}"))?;
    }
    #[cfg(not(unix))]
    {
        let _ = raw_target;
        return Err("Символические ссылки в Java runtime на этой платформе не поддерживаются.".to_owned());
    }

    Ok(())
}

fn write_archive_file<R: Read>(
    root: &Path,
    relative: &Path,
    reader: &mut R,
    expected_size: u64,
    mode: u32,
    total: &mut u64,
) -> Result<(), String> {
    if expected_size > MAX_FILE_BYTES {
        return Err("Один из файлов Java runtime превышает лимит 1 GiB.".to_owned());
    }

    *total = total.saturating_add(expected_size);
    if *total > MAX_EXTRACTED_BYTES {
        return Err("Распакованный Java runtime превышает лимит 4 GiB.".to_owned());
    }

    let target = confined_target(root, relative)?;
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)
        .map_err(|error| format!("Не удалось создать файл Java runtime: {error}"))?;

    let copied = io::copy(&mut reader.take(expected_size.saturating_add(1)), &mut output)
        .map_err(|error| format!("Не удалось распаковать Java runtime: {error}"))?;
    if copied != expected_size {
        return Err("Размер файла Java runtime не совпал с архивом.".to_owned());
    }

    output
        .flush()
        .map_err(|error| format!("Не удалось завершить файл Java runtime: {error}"))?;
    set_extracted_permissions(&target, if mode == 0 { 0o644 } else { mode })?;
    Ok(())
}

fn create_archive_directory(root: &Path, relative: &Path) -> Result<(), String> {
    // Confine the parent before creating the final component; create_dir_all()
    // on an untrusted path could otherwise follow a pre-existing directory symlink.
    let target = confined_target(root, relative)?;
    if fs::symlink_metadata(&target)
        .is_ok_and(|metadata| metadata.file_type().is_symlink())
    {
        return Err("Архив Java не может создавать каталоги через символические ссылки.".to_owned());
    }
    fs::create_dir_all(&target)
        .map_err(|error| format!("Не удалось создать папку Java runtime: {error}"))?;

    let canonical_root = root
        .canonicalize()
        .map_err(|error| format!("Не удалось проверить каталог Java runtime: {error}"))?;
    let canonical_target = target
        .canonicalize()
        .map_err(|error| format!("Не удалось проверить папку Java runtime: {error}"))?;
    if !canonical_target.starts_with(&canonical_root) {
        return Err("Архив Java создаёт каталог за пределами runtime.".to_owned());
    }
    Ok(())
}

fn extract_tar_gz(archive_path: &Path, destination: &Path) -> Result<(), String> {
    let file = File::open(archive_path)
        .map_err(|error| format!("Не удалось открыть архив Java: {error}"))?;
    let decoder = GzDecoder::new(file);
    let mut archive = tar::Archive::new(decoder);
    let entries = archive
        .entries()
        .map_err(|error| format!("Архив Java повреждён: {error}"))?;
    let mut total = 0u64;
    let mut count = 0usize;

    for entry in entries {
        let mut entry = entry
            .map_err(|error| format!("Не удалось прочитать файл Java runtime: {error}"))?;
        count += 1;
        if count > MAX_ARCHIVE_ENTRIES {
            return Err("В архиве Java слишком много файлов.".to_owned());
        }

        let raw_path = entry
            .path()
            .map_err(|error| format!("В архиве Java некорректный путь: {error}"))?
            .to_string_lossy()
            .into_owned();
        let relative = safe_archive_path(&raw_path)?;
        let entry_type = entry.header().entry_type();

        if entry_type.is_dir() {
            create_archive_directory(destination, &relative)?;
            continue;
        }

        if entry_type.is_symlink() {
            let link_target = entry
                .link_name()
                .map_err(|error| format!("Ссылка Java runtime повреждена: {error}"))?
                .ok_or_else(|| "У ссылки Java runtime отсутствует назначение.".to_owned())?
                .to_string_lossy()
                .into_owned();
            create_internal_symlink(destination, &relative, &link_target)?;
            continue;
        }

        if entry_type.is_file() {
            let size = entry
                .header()
                .size()
                .map_err(|error| format!("Размер файла Java runtime повреждён: {error}"))?;
            let mode = entry.header().mode().unwrap_or(0o644);
            write_archive_file(destination, &relative, &mut entry, size, mode, &mut total)?;
            continue;
        }

        return Err("Архив Java содержит неподдерживаемый специальный файл.".to_owned());
    }

    Ok(())
}

fn extract_zip(archive_path: &Path, destination: &Path) -> Result<(), String> {
    let file = File::open(archive_path)
        .map_err(|error| format!("Не удалось открыть архив Java: {error}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|error| format!("Архив Java повреждён: {error}"))?;

    if archive.len() > MAX_ARCHIVE_ENTRIES {
        return Err("В архиве Java слишком много файлов.".to_owned());
    }

    let mut total = 0u64;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|error| format!("Не удалось прочитать файл Java runtime: {error}"))?;
        let raw_path = entry.name().to_owned();
        let relative = safe_archive_path(&raw_path)?;
        let mode = entry.unix_mode().unwrap_or(0o644);

        if mode & 0o170000 == 0o120000 {
            return Err("ZIP Java runtime содержит неподдерживаемую символическую ссылку.".to_owned());
        }

        if entry.is_dir() {
            create_archive_directory(destination, &relative)?;
            continue;
        }

        let entry_size = entry.size();
        if entry_size > MAX_FILE_BYTES {
            return Err("Один из файлов Java runtime превышает лимит 1 GiB.".to_owned());
        }
        write_archive_file(
            destination,
            &relative,
            &mut entry,
            entry_size,
            mode,
            &mut total,
        )?;
    }

    Ok(())
}

fn find_java_executable(root: &Path) -> Result<PathBuf, String> {
    fn walk(
        root: &Path,
        directory: &Path,
        depth: usize,
        visited: &mut usize,
    ) -> Result<Option<PathBuf>, String> {
        if depth > 12 {
            return Ok(None);
        }

        for entry in fs::read_dir(directory)
            .map_err(|error| format!("Не удалось проверить Java runtime: {error}"))?
        {
            *visited += 1;
            if *visited > MAX_ARCHIVE_ENTRIES {
                return Err("В распакованном Java runtime слишком много элементов.".to_owned());
            }

            let entry = entry
                .map_err(|error| format!("Не удалось прочитать Java runtime: {error}"))?;
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path)
                .map_err(|error| format!("Не удалось проверить файл Java runtime: {error}"))?;

            if metadata.file_type().is_symlink() {
                let Ok(canonical) = path.canonicalize() else {
                    continue;
                };
                if !canonical.starts_with(root) {
                    return Err("Java runtime содержит ссылку за пределы установленного каталога.".to_owned());
                }
                let filename = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
                let expected = if cfg!(windows) { "java.exe" } else { "java" };
                if filename.eq_ignore_ascii_case(expected)
                    && canonical.metadata().is_ok_and(|metadata| metadata.is_file())
                    && path.parent().and_then(Path::file_name).is_some_and(|name| name == "bin")
                {
                    return Ok(Some(path));
                }
                continue;
            }

            if metadata.is_dir() {
                if let Some(found) = walk(root, &path, depth + 1, visited)? {
                    return Ok(Some(found));
                }
                continue;
            }

            let filename = path.file_name().and_then(|name| name.to_str()).unwrap_or("");
            let expected = if cfg!(windows) { "java.exe" } else { "java" };
            if filename.eq_ignore_ascii_case(expected)
                && metadata.is_file()
                && path.parent().and_then(Path::file_name).is_some_and(|name| name == "bin")
            {
                return Ok(Some(path));
            }
        }

        Ok(None)
    }

    let root = root
        .canonicalize()
        .map_err(|error| format!("Не удалось проверить установленную Java: {error}"))?;
    let mut visited = 0usize;
    walk(&root, &root, 0, &mut visited)?
        .ok_or_else(|| "В архиве не найден bin/java или bin/java.exe.".to_owned())
}

fn write_runtime_marker(
    stage: &Path,
    source: JavaRuntimeSource,
    major: u64,
    package: &PackageCandidate,
    details: &PackageDetails,
    java_relative: &Path,
) -> Result<(), String> {
    let marker = serde_json::json!({
        "provider": source.label(),
        "distribution": provider_id(source)?,
        "major_version": major,
        "java_version": package.java_version,
        "package_id": package.id,
        "filename": package.filename,
        "archive_type": package.archive_type,
        "checksum_type": details.checksum_type,
        "checksum": details.checksum,
        "java_executable": java_relative.to_string_lossy(),
    });

    let path = stage.join(".glowstone-java.json");
    let bytes = serde_json::to_vec_pretty(&marker)
        .map_err(|error| format!("Не удалось сохранить сведения Java runtime: {error}"))?;
    fs::write(path, bytes)
        .map_err(|error| format!("Не удалось сохранить сведения Java runtime: {error}"))
}

fn cached_java_executable(
    install_dir: &Path,
    source: JavaRuntimeSource,
    major: u64,
) -> Option<PathBuf> {
    let marker_path = install_dir.join(".glowstone-java.json");
    let marker: Value = serde_json::from_slice(&fs::read(marker_path).ok()?).ok()?;

    if marker["distribution"].as_str() != Some(provider_id(source).ok()?)
        || marker["major_version"].as_u64() != Some(major)
    {
        return None;
    }

    let raw = marker["java_executable"].as_str()?;
    let relative = safe_archive_path(raw).ok()?;
    let candidate = install_dir.join(relative);
    let root = install_dir.canonicalize().ok()?;
    let canonical = candidate.canonicalize().ok()?;
    if !canonical.starts_with(&root) || !canonical.is_file() {
        return None;
    }

    Some(candidate)
}

fn extract_archive(
    archive_path: &Path,
    destination: &Path,
    archive_type: &str,
    source: JavaRuntimeSource,
    major: u64,
    package: &PackageCandidate,
    details: &PackageDetails,
) -> Result<PathBuf, String> {
    fs::create_dir_all(destination)
        .map_err(|error| format!("Не удалось создать каталог установки Java: {error}"))?;
    let root = destination
        .canonicalize()
        .map_err(|error| format!("Не удалось проверить каталог установки Java: {error}"))?;

    match archive_type {
        "tar.gz" => extract_tar_gz(archive_path, &root)?,
        "zip" => extract_zip(archive_path, &root)?,
        other => return Err(format!("Формат архива Java {other} не поддерживается.")),
    }

    let executable = find_java_executable(&root)?;
    let java_relative = executable
        .strip_prefix(&root)
        .map_err(|_| "Java executable оказался за пределами runtime.".to_owned())?
        .to_path_buf();

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let metadata = fs::metadata(&executable)
            .map_err(|error| format!("Не удалось проверить права Java: {error}"))?;
        let mode = metadata.permissions().mode() | 0o111;
        fs::set_permissions(&executable, fs::Permissions::from_mode(mode))
            .map_err(|error| format!("Не удалось сделать Java executable: {error}"))?;
    }

    write_runtime_marker(
        &root,
        source,
        major,
        package,
        details,
        &java_relative,
    )?;

    Ok(java_relative)
}

async fn install_runtime(
    client: &reqwest::Client,
    source: JavaRuntimeSource,
    major: u64,
    data_root: &Path,
    log: &LaunchLog,
) -> Result<PathBuf, String> {
    let distro = provider_id(source)?;
    let platform = target_platform()?;
    let runtime_root = data_root.join("java-runtimes").join(distro);
    tokio::fs::create_dir_all(&runtime_root)
        .await
        .map_err(|error| format!("Не удалось создать каталог Java runtime: {error}"))?;

    let install_dir = runtime_root.join(format!("java-{major}"));
    if let Some(executable) = cached_java_executable(&install_dir, source, major) {
        game::push_launch_log(
            log,
            format!("Используется сохранённый {} Java {major}.", provider_label(source)),
        );
        return Ok(executable);
    }

    game::push_launch_log(
        log,
        format!(
            "Поиск {} Java {major} для {} / {}…",
            provider_label(source),
            platform.os,
            platform.architecture
        ),
    );

    let package = discover_package(client, distro, major, &platform).await?;
    if package.archive_type != platform.archive_type {
        return Err("Foojay вернул архив Java неподдерживаемого формата.".to_owned());
    }

    let details = package_details(client, &package).await?;
    let archive_path = runtime_root.join(format!(".download-{}.archive", uuid::Uuid::new_v4()));
    let stage_path = runtime_root.join(format!(".staging-{}", uuid::Uuid::new_v4()));

    game::push_launch_log(
        log,
        format!(
            "Скачивание {} {} ({}) и проверка SHA-256…",
            provider_label(source),
            package.java_version,
            package.filename
        ),
    );

    let download_result = download_archive(client, &package, &details, &archive_path).await;
    if let Err(error) = download_result {
        let _ = tokio::fs::remove_file(&archive_path).await;
        return Err(error);
    }

    game::push_launch_log(log, "Контрольная сумма Java совпала. Распаковываю runtime…");

    let archive_for_extract = archive_path.clone();
    let stage_for_extract = stage_path.clone();
    let archive_type = package.archive_type.clone();
    let package_for_extract = PackageCandidate {
        id: package.id.clone(),
        filename: package.filename.clone(),
        archive_type: package.archive_type.clone(),
        java_version: package.java_version.clone(),
        size: package.size,
    };
    let details_for_extract = PackageDetails {
        download_url: details.download_url.clone(),
        checksum: details.checksum.clone(),
        checksum_type: details.checksum_type.clone(),
    };

    let extraction = tokio::task::spawn_blocking(move || {
        extract_archive(
            &archive_for_extract,
            &stage_for_extract,
            &archive_type,
            source,
            major,
            &package_for_extract,
            &details_for_extract,
        )
    })
    .await
    .map_err(|error| format!("Распаковка Java завершилась с ошибкой: {error}"))?;

    let java_relative = match extraction {
        Ok(path) => path,
        Err(error) => {
            let _ = tokio::fs::remove_file(&archive_path).await;
            let _ = tokio::fs::remove_dir_all(&stage_path).await;
            return Err(error);
        }
    };

    let backup_path = runtime_root.join(format!(".previous-{}", uuid::Uuid::new_v4()));
    let had_previous = install_dir.exists();

    if had_previous {
        tokio::fs::rename(&install_dir, &backup_path)
            .await
            .map_err(|error| format!("Не удалось заменить старую Java: {error}"))?;
    }

    if let Err(error) = tokio::fs::rename(&stage_path, &install_dir).await {
        if had_previous {
            let _ = tokio::fs::rename(&backup_path, &install_dir).await;
        }
        let _ = tokio::fs::remove_file(&archive_path).await;
        let _ = tokio::fs::remove_dir_all(&stage_path).await;
        return Err(format!("Не удалось установить Java runtime: {error}"));
    }

    if had_previous {
        let _ = tokio::fs::remove_dir_all(&backup_path).await;
    }
    let _ = tokio::fs::remove_file(&archive_path).await;

    let executable = install_dir.join(java_relative);
    if !executable.is_file() {
        return Err("После установки Java executable не найден.".to_owned());
    }

    game::push_launch_log(
        log,
        format!(
            "{} Java {} установлен: {}",
            provider_label(source),
            major,
            executable.display()
        ),
    );

    Ok(executable)
}

pub async fn ensure_runtime(
    source: JavaRuntimeSource,
    minecraft_version: &str,
    data_root: &Path,
    log: &LaunchLog,
) -> Result<PathBuf, String> {
    let client = http_client()?;
    let (resolved_version, major) =
        required_java_major(&client, minecraft_version, data_root).await?;

    game::push_launch_log(
        log,
        format!(
            "Для Minecraft {resolved_version} требуется Java {major}. Выбран {}.",
            provider_label(source)
        ),
    );

    install_runtime(&client, source, major, data_root, log).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_archive_paths_that_escape_the_runtime() {
        assert!(safe_archive_path("jdk-21/bin/java").is_ok());
        assert!(safe_archive_path("../outside").is_err());
        assert!(safe_archive_path("/etc/passwd").is_err());
        assert!(safe_archive_path("C:/Windows/java.exe").is_err());
        assert!(safe_archive_path("bin\\java.exe").is_err());
    }

    #[test]
    fn rejects_symlinks_that_escape_the_runtime() {
        assert!(safe_symlink_target(Path::new("jdk/lib/link"), "../../outside").is_ok());
        assert!(safe_symlink_target(Path::new("bin/java"), "../../../outside").is_err());
        assert!(safe_symlink_target(Path::new("bin/java"), "/etc/passwd").is_err());
    }

    #[test]
    fn chooses_legacy_java_majors_when_mojang_metadata_has_no_java_version() {
        assert_eq!(legacy_java_major("1.16.5"), 8);
        assert_eq!(legacy_java_major("1.17.1"), 16);
        assert_eq!(legacy_java_major("1.18.2"), 17);
        assert_eq!(legacy_java_major("1.20.4"), 17);
        assert_eq!(legacy_java_major("1.20.6"), 21);
    }
}
