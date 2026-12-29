//! Local clipboard screenshot import.
//!
//! Clipboard images are handled exactly like files chosen from disk: write a temporary PNG,
//! run the existing local OCR pipeline, then delete the temporary copy. Nothing is uploaded.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use arboard::{Clipboard, Error as ClipboardError};
use image::RgbaImage;

use crate::models::OcrRecognition;

const ASPECT_TOLERANCE: f32 = 0.045;
const SCREENSHOT_KINDS: [(&str, &str, u32, u32); 3] = [
    ("character", "人物状态", 254, 446),
    ("skills", "师门技能", 450, 460),
    ("bag", "道具行囊", 311, 451),
];
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Read a screenshot from the Windows clipboard and recognize it locally.
///
/// `kind` is `None` for automatic detection from the screenshot's aspect ratio, or one
/// of `character` / `skills` / `bag` to force a specific OCR target.
pub fn recognize_clipboard(kind: Option<&str>) -> Result<OcrRecognition, String> {
    if let Some(requested) = kind {
        if !SCREENSHOT_KINDS
            .iter()
            .any(|(key, _, _, _)| *key == requested)
        {
            return Err("未知的截图类型".into());
        }
    }
    let image = read_clipboard_image()?;
    recognize_clipboard_image(image, kind)
}

fn read_clipboard_image() -> Result<RgbaImage, String> {
    let mut clipboard = Clipboard::new().map_err(|error| match error {
        ClipboardError::ClipboardOccupied => {
            "剪贴板正被其他程序占用，请稍等片刻再试，或使用“选择截图”。".to_string()
        }
        other => format!("无法访问系统剪贴板：{other}"),
    })?;
    let data = clipboard.get_image().map_err(|error| match error {
        ClipboardError::ContentNotAvailable => {
            "剪贴板里没有图片。请先复制完整的游戏窗口截图（如使用系统截图工具或 Win+Shift+S），再点“粘贴截图”或按 Ctrl+V。".to_string()
        }
        ClipboardError::ClipboardOccupied => {
            "剪贴板正被其他程序占用，请稍等片刻再试，或使用“选择截图”。".to_string()
        }
        ClipboardError::ConversionFailure => {
            "剪贴板里的图片格式无法读取，请重新复制一张游戏窗口截图，或使用“选择截图”。".to_string()
        }
        other => format!("读取剪贴板图片失败：{other}"),
    })?;
    let width =
        u32::try_from(data.width).map_err(|_| "剪贴板图片尺寸超出支持范围。".to_string())?;
    let height =
        u32::try_from(data.height).map_err(|_| "剪贴板图片尺寸超出支持范围。".to_string())?;
    RgbaImage::from_raw(width, height, data.bytes.into_owned()).ok_or_else(|| {
        format!("剪贴板图片的像素数据不完整（{width}×{height}），请重新复制后再试。")
    })
}

/// Classify a full game-window screenshot by its aspect ratio.
pub(crate) fn classify_screenshot(width: u32, height: u32) -> Result<&'static str, String> {
    if width == 0 || height == 0 {
        return Err("剪贴板图片尺寸为空，无法识别。".into());
    }
    let ratio = width as f32 / height as f32;
    let best = SCREENSHOT_KINDS
        .iter()
        .map(|(kind, label, reference_width, reference_height)| {
            let reference = *reference_width as f32 / *reference_height as f32;
            let relative = ((ratio - reference) / reference).abs();
            (*kind, *label, relative)
        })
        .min_by(|left, right| left.2.total_cmp(&right.2))
        .expect("three screenshot kinds are configured");
    if best.2 > ASPECT_TOLERANCE {
        return Err(format!(
            "剪贴板图片（{width}×{height}）看起来不是完整的游戏窗口截图。请直接复制完整的“人物状态”“主技能”或“道具行囊”窗口，不要带入桌面或其他窗口后再粘贴。"
        ));
    }
    Ok(best.0)
}

fn recognize_clipboard_image(
    image: RgbaImage,
    kind: Option<&str>,
) -> Result<OcrRecognition, String> {
    let (width, height) = image.dimensions();
    let resolved_kind = match kind {
        Some(requested) => requested,
        None => classify_screenshot(width, height)?,
    };
    let path = temp_png_path();
    image
        .save(&path)
        .map_err(|error| format!("无法准备剪贴板截图的本地 OCR 临时图片：{error}"))?;
    let path_text = match path.to_str() {
        Some(text) => text.to_string(),
        None => {
            let _ = fs::remove_file(&path);
            return Err("本地 OCR 临时图片路径不是有效的 Unicode 文本。".into());
        }
    };
    let outcome = crate::ocr::recognize_screenshot(&path_text, resolved_kind);
    let _ = fs::remove_file(&path);
    outcome
}

fn temp_png_path() -> PathBuf {
    let serial = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or(0);
    std::env::temp_dir().join(format!(
        "mhxy-growth-ledger-clipboard-{}-{}-{}.png",
        std::process::id(),
        millis,
        serial
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("fixtures")
            .join("screenshots")
            .join(name)
    }

    #[test]
    fn classifies_the_three_full_window_screenshots() {
        assert_eq!(classify_screenshot(254, 446).unwrap(), "character");
        assert_eq!(classify_screenshot(444, 459).unwrap(), "skills");
        assert_eq!(classify_screenshot(450, 460).unwrap(), "skills");
        assert_eq!(classify_screenshot(445, 462).unwrap(), "skills");
        assert_eq!(classify_screenshot(311, 451).unwrap(), "bag");
        assert_eq!(classify_screenshot(508, 892).unwrap(), "character");
    }

    #[test]
    fn rejects_unrelated_or_cropped_clipboard_images() {
        let error = classify_screenshot(1920, 1080).unwrap_err();
        assert!(error.contains("不是完整的游戏窗口截图"));
        assert!(classify_screenshot(450, 300).is_err());
        assert!(classify_screenshot(0, 460).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn automatic_clipboard_recognition_uses_the_screenshot_kind() {
        // Exercise the same RGBA → temporary PNG → local OCR path as a clipboard image
        // without touching the user's actual clipboard during tests.
        for (name, expected_kind) in [
            ("skills_difu.png", "skills"),
            ("bag.png", "bag"),
            ("character.png", "character"),
        ] {
            let image = image::open(fixture(name)).unwrap().to_rgba8();
            let result = match recognize_clipboard_image(image, None) {
                Ok(result) => result,
                Err(error) if error.contains("OCR") || error.contains("语言") => {
                    eprintln!("Skipping Windows OCR clipboard-image test: {error}");
                    return;
                }
                Err(error) => panic!("{name}: {error}"),
            };
            match (expected_kind, result) {
                ("skills", OcrRecognition::Skills(recognition)) => {
                    let levels: Vec<u32> =
                        recognition.levels.iter().map(|skill| skill.level).collect();
                    assert_eq!(levels, vec![35, 65, 65, 50, 30, 55, 20]);
                    assert!(recognition.warnings.is_empty());
                }
                ("bag", OcrRecognition::Bag(recognition)) => {
                    assert_eq!(recognition.reserve, 65_999);
                    assert_eq!(recognition.cash, 1_185_607);
                    let avatar = recognition
                        .avatar
                        .expect("bag recognition extracts the portrait");
                    assert!(avatar.starts_with("data:image/png;base64,"));
                    assert!(avatar.len() > 5_000);
                }
                ("character", OcrRecognition::Character(recognition)) => {
                    assert_eq!(recognition.name, "天天开心く");
                    assert_eq!(recognition.level, 55);
                }
                (_, other) => panic!("{name}: unexpected OCR kind {other:?}"),
            }
        }
    }
}
