//! Glowstone's account-owned cape collection.
//!
//! Cape assets are stored as RGBA PNG frames at their imported resolution
//! (from 64x32 up to 1024x512) so Java and Horizon adapters can share them.
use std::io::Cursor;
use std::num::NonZeroU64;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gif::{ColorOutput, DecodeOptions, MemoryLimit};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::store;

pub const CAPE_WIDTH: u32 = 64;
pub const CAPE_HEIGHT: u32 = 32;
pub const MAX_CAPE_WIDTH: u32 = 1024;
pub const MAX_CAPE_HEIGHT: u32 = 512;
const MAX_SOURCE_BYTES: usize = 32 * 1024 * 1024;
const MAX_FRAMES: usize = 120;
const MAX_GAME_MOD_FRAMES: usize = 16;
const MAX_FRAME_BYTES: u64 = (MAX_CAPE_WIDTH * MAX_CAPE_HEIGHT * 4) as u64;
const MAX_DECODED_BYTES: u64 = 128 * 1024 * 1024;
const COLLECTION_FILE: &str = "capes.json";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapeSourceFormat {
    Png,
    Gif,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapeEntry {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub frame_count: usize,
    pub animated: bool,
    pub source_format: CapeSourceFormat,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct CapeCollection {
    pub capes: Vec<CapeEntry>,
    pub active_cape_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CapeFrame {
    pub width: u32,
    pub height: u32,
    pub pixels: Arc<Vec<[u8; 4]>>,
    /// Frame duration in milliseconds, clamped to a safe and useful range.
    pub duration_ms: u16,
}

struct DecodedFrame {
    width: u32,
    height: u32,
    pixels: Vec<[u8; 4]>,
    duration_ms: u16,
}

fn is_valid_cape_dimensions(width: u32, height: u32) -> bool {
    width >= CAPE_WIDTH
        && height >= CAPE_HEIGHT
        && width <= MAX_CAPE_WIDTH
        && height <= MAX_CAPE_HEIGHT
        && u64::from(width) == u64::from(height) * 2
}

fn validate_cape_dimensions(width: u32, height: u32) -> Result<(), String> {
    if is_valid_cape_dimensions(width, height) {
        Ok(())
    } else {
        Err("Размер плаща должен быть от 64×32 до 1024×512 пикселей с пропорцией 2:1.".to_owned())
    }
}

fn account_directory(account_uuid: &str) -> Result<PathBuf, String> {
    let account_id = Uuid::parse_str(account_uuid)
        .map_err(|_| "Некорректный UUID игрового аккаунта для плащей.".to_owned())?;
    Ok(store::app_data_dir()?.join("capes").join(account_id.to_string()))
}

fn cape_directory(account_uuid: &str, cape_id: &str) -> Result<PathBuf, String> {
    let account_id = Uuid::parse_str(account_uuid)
        .map_err(|_| "Некорректный UUID игрового аккаунта для плащей.".to_owned())?;
    let cape_id = Uuid::parse_str(cape_id)
        .map_err(|_| "Некорректный идентификатор плаща.".to_owned())?;
    Ok(store::app_data_dir()?
        .join("capes")
        .join(account_id.to_string())
        .join(cape_id.to_string()))
}

fn collection_path(account_uuid: &str) -> Result<PathBuf, String> {
    Ok(account_directory(account_uuid)?.join(COLLECTION_FILE))
}

fn clean_cape_name(value: &str) -> Result<String, String> {
    let name = value.trim();
    if name.is_empty()
        || name.chars().count() > 32
        || name.chars().any(char::is_control)
    {
        return Err("Название плаща должно содержать от 1 до 32 обычных символов.".to_owned());
    }
    Ok(name.to_owned())
}

fn save_collection(account_uuid: &str, collection: &CapeCollection) -> Result<(), String> {
    let directory = account_directory(account_uuid)?;
    std::fs::create_dir_all(&directory)
        .map_err(|error| format!("Не удалось создать каталог плащей: {error}"))?;
    let path = directory.join(COLLECTION_FILE);
    let temporary = directory.join("capes.json.tmp");
    let bytes = serde_json::to_vec_pretty(collection)
        .map_err(|error| format!("Не удалось подготовить список плащей: {error}"))?;
    std::fs::write(&temporary, bytes)
        .map_err(|error| format!("Не удалось сохранить список плащей: {error}"))?;
    if path.exists() {
        std::fs::remove_file(&path)
            .map_err(|error| format!("Не удалось заменить список плащей: {error}"))?;
    }
    std::fs::rename(&temporary, &path)
        .map_err(|error| format!("Не удалось завершить сохранение списка плащей: {error}"))
}

pub fn load_collection(account_uuid: &str) -> Result<CapeCollection, String> {
    let path = collection_path(account_uuid)?;
    if !path.exists() {
        return Ok(CapeCollection::default());
    }
    let bytes = std::fs::read(path)
        .map_err(|error| format!("Не удалось прочитать список плащей: {error}"))?;
    let collection: CapeCollection = serde_json::from_slice(&bytes)
        .map_err(|error| format!("Список плащей повреждён: {error}"))?;

    if collection.capes.len() > 10_000 {
        return Err("В списке плащей слишком много записей.".to_owned());
    }
    for cape in &collection.capes {
        Uuid::parse_str(&cape.id)
            .map_err(|_| "В списке плащей найден некорректный ID.".to_owned())?;
        if cape.frame_count == 0 || cape.frame_count > MAX_FRAMES
            || !is_valid_cape_dimensions(cape.width, cape.height)
        {
            return Err("В списке плащей найдены некорректные данные.".to_owned());
        }
    }
    Ok(collection)
}

fn decode_png(bytes: &[u8]) -> Result<Vec<DecodedFrame>, String> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()
        .map_err(|error| format!("Не удалось прочитать PNG плаща: {error}"))?;
    let width = reader.info().width;
    let height = reader.info().height;
    validate_cape_dimensions(width, height)?;
    let pixel_count = (width as usize) * (height as usize);
    let mut buffer = vec![0; reader.output_buffer_size()];
    let output = reader.next_frame(&mut buffer)
        .map_err(|error| format!("Не удалось декодировать PNG плаща: {error}"))?;
    if output.width != width || output.height != height {
        return Err("Размер декодированной текстуры плаща не совпадает с заголовком PNG.".to_owned());
    }

    let decoded = &buffer[..output.buffer_size()];
    let mut pixels = Vec::with_capacity(pixel_count);
    match output.color_type {
        png::ColorType::Rgba => {
            for pixel in decoded.chunks_exact(4) {
                pixels.push([pixel[0], pixel[1], pixel[2], pixel[3]]);
            }
        }
        png::ColorType::Rgb => {
            for pixel in decoded.chunks_exact(3) {
                pixels.push([pixel[0], pixel[1], pixel[2], 255]);
            }
        }
        png::ColorType::Grayscale => {
            for value in decoded {
                pixels.push([*value, *value, *value, 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for pixel in decoded.chunks_exact(2) {
                pixels.push([pixel[0], pixel[0], pixel[0], pixel[1]]);
            }
        }
        png::ColorType::Indexed => {
            return Err("Не удалось преобразовать палитровый PNG плаща.".to_owned());
        }
    }
    if pixels.len() != pixel_count {
        return Err("PNG плаща содержит некорректное количество пикселей.".to_owned());
    }
    Ok(vec![DecodedFrame { width, height, pixels, duration_ms: 1000 }])
}

fn decode_gif(bytes: &[u8]) -> Result<Vec<DecodedFrame>, String> {
    let mut options = DecodeOptions::new();
    // Indexed frames retain the palette/transparent index needed by gif-dispose.
    options.set_color_output(ColorOutput::Indexed);
    options.set_memory_limit(MemoryLimit::Bytes(
        NonZeroU64::new(MAX_FRAME_BYTES).expect("cape frame memory limit is non-zero"),
    ));
    options.check_frame_consistency(true);

    let mut decoder = options.read_info(Cursor::new(bytes))
        .map_err(|error| format!("Не удалось открыть GIF плаща: {error}"))?;
    let width = decoder.width() as u32;
    let height = decoder.height() as u32;
    validate_cape_dimensions(width, height)?;
    let pixel_count = (width as usize) * (height as usize);
    let frame_bytes = u64::from(width) * u64::from(height) * 4;
    let mut decoded_bytes = 0_u64;

    // GIF frames are often only changed rectangles. Compose them onto the logical
    // canvas and honour transparency plus disposal methods before saving each frame.
    let mut screen = gif_dispose::Screen::new_decoder(&decoder);
    let mut frames = Vec::new();
    while let Some(frame) = decoder.read_next_frame()
        .map_err(|error| format!("Не удалось декодировать GIF плаща: {error}"))?
    {
        if frames.len() >= MAX_FRAMES {
            return Err(format!("В GIF слишком много кадров. Максимум: {MAX_FRAMES}."));
        }
        screen.blit_frame(frame)
            .map_err(|error| format!("Не удалось собрать кадр GIF плаща: {error}"))?;

        if decoded_bytes.saturating_add(frame_bytes) > MAX_DECODED_BYTES {
            return Err("Анимация слишком большая для безопасного импорта. Уменьши разрешение или количество кадров.".to_owned());
        }
        let rgba = screen.pixels_rgba();
        let pixels = rgba.pixels()
            .map(|pixel| [pixel.r, pixel.g, pixel.b, pixel.a])
            .collect::<Vec<_>>();
        if pixels.len() != pixel_count {
            return Err("GIF содержит кадр с некорректным размером.".to_owned());
        }
        decoded_bytes += frame_bytes;

        let duration_ms = if frame.delay == 0 {
            100
        } else {
            (u32::from(frame.delay) * 10).clamp(40, 10_000) as u16
        };
        frames.push(DecodedFrame { width, height, pixels, duration_ms });
    }

    if frames.is_empty() {
        return Err("В GIF не найдено ни одного кадра.".to_owned());
    }
    Ok(frames)
}

fn encode_game_gif(frames: &[DecodedFrame]) -> Result<Vec<u8>, String> {
    let Some(first) = frames.first() else {
        return Err("Не удалось подготовить GIF для игрового мода: нет кадров.".to_owned());
    };
    let width = u16::try_from(first.width)
        .map_err(|_| "Ширина GIF превышает ограничение игрового мода.".to_owned())?;
    let height = u16::try_from(first.height)
        .map_err(|_| "Высота GIF превышает ограничение игрового мода.".to_owned())?;
    let output_count = frames.len().min(MAX_GAME_MOD_FRAMES);
    let mut bytes = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut bytes, width, height, &[])
            .map_err(|error| format!("Не удалось создать GIF для игрового мода: {error}"))?;
        encoder.set_repeat(gif::Repeat::Infinite)
            .map_err(|error| format!("Не удалось включить цикл анимации: {error}"))?;

        for output_index in 0..output_count {
            let start = output_index * frames.len() / output_count;
            let end = (output_index + 1) * frames.len() / output_count;
            let source = &frames[start];
            if source.width != first.width || source.height != first.height {
                return Err("Кадры анимации имеют разные размеры.".to_owned());
            }

            let duration_ms = frames[start..end].iter()
                .map(|frame| u64::from(frame.duration_ms))
                .sum::<u64>();
            let mut rgba = Vec::with_capacity(source.pixels.len() * 4);
            for pixel in &source.pixels {
                rgba.extend_from_slice(pixel);
            }
            let mut output_frame = gif::Frame::from_rgba_speed(width, height, &mut rgba, 10);
            output_frame.delay = ((duration_ms / 10).clamp(4, u64::from(u16::MAX))) as u16;
            encoder.write_frame(&output_frame)
                .map_err(|error| format!("Не удалось записать кадр GIF для игрового мода: {error}"))?;
        }
    }
    Ok(bytes)
}

fn encode_png(pixels: &[[u8; 4]], width: u32, height: u32) -> Result<Vec<u8>, String> {
    let pixel_count = (width as usize) * (height as usize);
    if !is_valid_cape_dimensions(width, height) || pixels.len() != pixel_count {
        return Err("Невозможно сохранить кадр плаща с некорректным размером.".to_owned());
    }
    let mut bytes = Vec::with_capacity(pixel_count * 4 + 128);
    {
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()
            .map_err(|error| format!("Не удалось подготовить PNG плаща: {error}"))?;
        let flattened: Vec<u8> = pixels.iter().flat_map(|pixel| pixel.iter().copied()).collect();
        writer.write_image_data(&flattened)
            .map_err(|error| format!("Не удалось записать PNG плаща: {error}"))?;
    }
    Ok(bytes)
}

fn write_frames(directory: &Path, frames: &[DecodedFrame]) -> Result<(), String> {
    std::fs::create_dir_all(directory)
        .map_err(|error| format!("Не удалось создать каталог текстур плаща: {error}"))?;
    for (index, frame) in frames.iter().enumerate() {
        let path = directory.join(format!("frame-{index:03}.png"));
        let temporary = directory.join(format!("frame-{index:03}.png.tmp"));
        let bytes = encode_png(&frame.pixels, frame.width, frame.height)?;
        std::fs::write(&temporary, bytes)
            .map_err(|error| format!("Не удалось сохранить кадр плаща: {error}"))?;
        std::fs::rename(&temporary, &path)
            .map_err(|error| format!("Не удалось завершить сохранение кадра плаща: {error}"))?;
    }
    let durations: Vec<u16> = frames.iter().map(|frame| frame.duration_ms).collect();
    let duration_bytes = serde_json::to_vec(&durations)
        .map_err(|error| format!("Не удалось подготовить тайминги анимации: {error}"))?;
    std::fs::write(directory.join("durations.json"), duration_bytes)
        .map_err(|error| format!("Не удалось сохранить тайминги анимации: {error}"))?;
    Ok(())
}

pub fn import_cape(
    account_uuid: &str,
    name: &str,
    source_bytes: &[u8],
) -> Result<CapeCollection, String> {
    let name = clean_cape_name(name)?;
    // Validate the account before doing potentially expensive image decoding.
    let _ = account_directory(account_uuid)?;
    if source_bytes.is_empty() || source_bytes.len() > MAX_SOURCE_BYTES {
        return Err("Файл плаща должен быть не больше 32 МБ.".to_owned());
    }

    let (source_format, frames) = if source_bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        (CapeSourceFormat::Png, decode_png(source_bytes)?)
    } else if source_bytes.starts_with(b"GIF87a") || source_bytes.starts_with(b"GIF89a") {
        (CapeSourceFormat::Gif, decode_gif(source_bytes)?)
    } else {
        return Err("Поддерживаются только PNG и анимированные GIF-файлы.".to_owned());
    };

    let mut collection = load_collection(account_uuid)?;
    let id = Uuid::new_v4().to_string();
    let directory = cape_directory(account_uuid, &id)?;
    if let Err(error) = write_frames(&directory, &frames) {
        let _ = std::fs::remove_dir_all(&directory);
        return Err(error);
    }
    let source_extension = match source_format {
        CapeSourceFormat::Png => "png",
        CapeSourceFormat::Gif => "gif",
    };
    if let Err(error) = std::fs::write(directory.join(format!("source.{source_extension}")), source_bytes) {
        let _ = std::fs::remove_dir_all(&directory);
        return Err(format!("Не удалось сохранить исходный файл плаща: {error}"));
    }
    let game_import_bytes = match source_format {
        CapeSourceFormat::Png => source_bytes.to_vec(),
        CapeSourceFormat::Gif => match encode_game_gif(&frames) {
            Ok(bytes) => bytes,
            Err(error) => {
                let _ = std::fs::remove_dir_all(&directory);
                return Err(error);
            }
        },
    };
    if let Err(error) = std::fs::write(
        directory.join(format!("game-import.{source_extension}")),
        game_import_bytes,
    ) {
        let _ = std::fs::remove_dir_all(&directory);
        return Err(format!("Не удалось подготовить файл для игрового мода: {error}"));
    }

    let entry = CapeEntry {
        id: id.clone(),
        name,
        width: frames[0].width,
        height: frames[0].height,
        frame_count: frames.len(),
        animated: frames.len() > 1,
        source_format,
    };
    collection.capes.push(entry);
    if collection.active_cape_id.is_none() {
        collection.active_cape_id = Some(id);
    }
    if let Err(error) = save_collection(account_uuid, &collection) {
        let _ = std::fs::remove_dir_all(&directory);
        return Err(error);
    }
    Ok(collection)
}

pub fn load_frames(account_uuid: &str, cape_id: &str) -> Result<Vec<CapeFrame>, String> {
    let collection = load_collection(account_uuid)?;
    let cape = collection.capes.iter()
        .find(|cape| cape.id == cape_id)
        .ok_or_else(|| "Плащ не найден в гардеробе аккаунта.".to_owned())?;
    let directory = cape_directory(account_uuid, cape_id)?;
    let duration_bytes = std::fs::read(directory.join("durations.json")).ok();
    let durations: Vec<u16> = duration_bytes
        .as_deref()
        .and_then(|bytes| serde_json::from_slice(bytes).ok())
        .unwrap_or_default();

    let mut frames = Vec::with_capacity(cape.frame_count);
    for index in 0..cape.frame_count {
        let path = directory.join(format!("frame-{index:03}.png"));
        let bytes = std::fs::read(&path)
            .map_err(|error| format!("Не удалось прочитать кадр плаща: {error}"))?;
        let frame = decode_png(&bytes)?
            .into_iter()
            .next()
            .ok_or_else(|| "Не удалось декодировать кадр плаща.".to_owned())?;
        if frame.width != cape.width || frame.height != cape.height {
            return Err("Размер сохранённого кадра не совпадает с данными коллекции.".to_owned());
        }
        frames.push(CapeFrame {
            width: frame.width,
            height: frame.height,
            pixels: Arc::new(frame.pixels),
            duration_ms: durations.get(index).copied().unwrap_or(100).clamp(40, 10_000),
        });
    }
    Ok(frames)
}

/// Returns the original PNG/GIF file so the user can import the same
/// texture into a compatible in-game cape mod.
pub fn source_file_path(account_uuid: &str, cape_id: &str) -> Result<PathBuf, String> {
    let collection = load_collection(account_uuid)?;
    let cape = collection.capes.iter()
        .find(|cape| cape.id == cape_id)
        .ok_or_else(|| "Плащ не найден в гардеробе аккаунта.".to_owned())?;
    let directory = cape_directory(account_uuid, cape_id)?;
    let extension = match cape.source_format {
        CapeSourceFormat::Png => "png",
        CapeSourceFormat::Gif => "gif",
    };
    let path = directory.join(format!("game-import.{extension}"));
    if !path.is_file() {
        // Older collections predate the separate game-import asset. Rebuild it
        // from the already-normalised frame PNGs, preserving the original
        // collection and avoiding a second manual import.
        let stored_frames = load_frames(account_uuid, cape_id)?;
        let decoded_frames = stored_frames.iter()
            .map(|frame| DecodedFrame {
                width: frame.width,
                height: frame.height,
                pixels: frame.pixels.as_ref().clone(),
                duration_ms: frame.duration_ms,
            })
            .collect::<Vec<_>>();
        let bytes = match cape.source_format {
            CapeSourceFormat::Png => {
                let frame = decoded_frames.first()
                    .ok_or_else(|| "У плаща нет сохранённого кадра.".to_owned())?;
                encode_png(&frame.pixels, frame.width, frame.height)?
            }
            CapeSourceFormat::Gif => encode_game_gif(&decoded_frames)?,
        };
        std::fs::write(&path, bytes)
            .map_err(|error| format!("Не удалось подготовить файл для игрового мода: {error}"))?;
    }
    Ok(path)
}

pub fn set_active_cape(account_uuid: &str, cape_id: &str) -> Result<CapeCollection, String> {
    let mut collection = load_collection(account_uuid)?;
    if !collection.capes.iter().any(|cape| cape.id == cape_id) {
        return Err("Плащ не найден в этом аккаунте.".to_owned());
    }
    let directory = cape_directory(account_uuid, cape_id)?;
    if !directory.join("frame-000.png").is_file() {
        return Err("Файл активного плаща отсутствует. Импортируй его заново.".to_owned());
    }
    collection.active_cape_id = Some(cape_id.to_owned());
    save_collection(account_uuid, &collection)?;
    Ok(collection)
}

pub fn delete_cape(account_uuid: &str, cape_id: &str) -> Result<CapeCollection, String> {
    let mut collection = load_collection(account_uuid)?;
    let Some(index) = collection.capes.iter().position(|cape| cape.id == cape_id) else {
        return Err("Плащ уже удалён или не найден.".to_owned());
    };
    let directory = cape_directory(account_uuid, cape_id)?;
    collection.capes.remove(index);
    if collection.active_cape_id.as_deref() == Some(cape_id) {
        collection.active_cape_id = collection.capes.first().map(|cape| cape.id.clone());
    }
    save_collection(account_uuid, &collection)?;
    if directory.exists() {
        // A leftover asset directory is harmless; keep collection state consistent.
        let _ = std::fs::remove_dir_all(&directory);
    }
    Ok(collection)
}

pub fn active_cape_directory(account_uuid: &str) -> Result<Option<PathBuf>, String> {
    let collection = load_collection(account_uuid)?;
    let Some(active_id) = collection.active_cape_id.as_deref() else {
        return Ok(None);
    };
    let cape = collection.capes.iter()
        .find(|cape| cape.id == active_id)
        .ok_or_else(|| "Активный плащ отсутствует в коллекции аккаунта.".to_owned())?;
    let directory = cape_directory(account_uuid, &cape.id)?;
    if !directory.join("frame-000.png").is_file() {
        return Err("Файлы активного плаща отсутствуют. Импортируй его заново.".to_owned());
    }
    Ok(Some(directory))
}

fn horizon_cape_pixels(frame: &CapeFrame) -> Result<Vec<[u8; 4]>, String> {
    let source_len = frame.width as usize * frame.height as usize;
    if !is_valid_cape_dimensions(frame.width, frame.height)
        || frame.pixels.len() != source_len
    {
        return Err("Кадр плаща нельзя преобразовать в текстуру Horizon.".to_owned());
    }

    let mut pixels = Vec::with_capacity((CAPE_WIDTH * CAPE_HEIGHT) as usize);
    for y in 0..CAPE_HEIGHT {
        for x in 0..CAPE_WIDTH {
            let source_x = (u64::from(x) * u64::from(frame.width) / u64::from(CAPE_WIDTH)) as u32;
            let source_y = (u64::from(y) * u64::from(frame.height) / u64::from(CAPE_HEIGHT)) as u32;
            let index = (source_y.min(frame.height - 1) * frame.width
                + source_x.min(frame.width - 1)) as usize;
            pixels.push(frame.pixels[index]);
        }
    }
    Ok(pixels)
}

/// Export the active cape as a standard 64×32 PNG for Horizon Offline.
///
/// Horizon's native renderer accepts one PNG through HORIZON_OFFLINE_CAPE.
/// GIF animation remains available in the Java cape mod; Horizon currently
/// consumes the first frame as a static texture.
pub fn active_cape_png_path(account_uuid: &str) -> Result<Option<PathBuf>, String> {
    let Some(directory) = active_cape_directory(account_uuid)? else {
        return Ok(None);
    };
    let collection = load_collection(account_uuid)?;
    let active_id = collection.active_cape_id.as_deref()
        .ok_or_else(|| "Для аккаунта не выбран активный плащ.".to_owned())?;
    let frames = load_frames(account_uuid, active_id)?;
    let frame = frames.first()
        .ok_or_else(|| "У активного плаща нет сохранённых кадров.".to_owned())?;

    let pixels = horizon_cape_pixels(frame)?;
    let bytes = encode_png(&pixels, CAPE_WIDTH, CAPE_HEIGHT)?;
    let path = directory.join("horizon-active.png");
    // Write directly so selecting another cape can replace the existing file
    // on Windows too (std::fs::rename does not replace an existing target there).
    std::fs::write(&path, bytes)
        .map_err(|error| format!("Не удалось сохранить плащ для Horizon: {error}"))?;
    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_cape_names() {
        assert!(clean_cape_name("").is_err());
        assert!(clean_cape_name("  \n  ").is_err());
        assert!(clean_cape_name(&"x".repeat(33)).is_err());
        assert!(clean_cape_name("Glowstone").is_ok());
    }

    #[test]
    fn accepts_standard_and_hd_cape_dimensions() {
        assert!(is_valid_cape_dimensions(64, 32));
        assert!(is_valid_cape_dimensions(128, 64));
        assert!(is_valid_cape_dimensions(1024, 512));
        assert!(!is_valid_cape_dimensions(32, 16));
        assert!(!is_valid_cape_dimensions(1025, 512));
        assert!(!is_valid_cape_dimensions(1024, 513));
        assert!(!is_valid_cape_dimensions(1024, 256));
    }

    #[test]
    fn hd_cape_is_resampled_to_horizon_standard_texture() {
        let pixels = (0..(128 * 64))
            .map(|index| {
                let x = (index % 128) as u8;
                let y = (index / 128) as u8;
                [x, y, 77, 255]
            })
            .collect::<Vec<_>>();
        let frame = CapeFrame {
            width: 128,
            height: 64,
            pixels: Arc::new(pixels),
            duration_ms: 100,
        };
        let resampled = horizon_cape_pixels(&frame).unwrap();
        assert_eq!(resampled.len(), (64 * 32) as usize);
        assert_eq!(resampled[0], [0, 0, 77, 255]);
        assert_eq!(resampled[1], [2, 0, 77, 255]);
        assert_eq!(resampled[64], [0, 2, 77, 255]);
        assert_eq!(resampled[63 + 31 * 64], [126, 62, 77, 255]);
    }

    #[test]
    fn rejects_paths_that_are_not_uuids() {
        assert!(account_directory("../outside").is_err());
        assert!(cape_directory("123e4567-e89b-12d3-a456-426614174000", "../outside").is_err());
    }
}
