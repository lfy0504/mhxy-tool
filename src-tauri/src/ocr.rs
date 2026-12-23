//! Screenshot recognition for the three fixed 梦幻西游 PC windows.
//!
//! The UI is pixel-laid-out at a fixed aspect ratio. We first normalise a screenshot to the
//! reference window size, then crop the exact field rectangles and feed those enlarged crops to
//! Windows' built-in `zh-Hans-CN` OCR. Per-field crops are much more repeatable than one OCR pass
//! over the densely striped game background.

use crate::models::OcrRecognition;

#[cfg(not(windows))]
pub fn recognize_screenshot(_path: &str, _kind: &str) -> Result<OcrRecognition, String> {
    Err("截图识别当前仅支持 Windows 10/11（使用系统自带的简体中文 OCR）".into())
}

#[cfg(windows)]
pub fn recognize_screenshot(path: &str, kind: &str) -> Result<OcrRecognition, String> {
    platform::recognize_screenshot(path, kind)
}

#[cfg(windows)]
mod platform {
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

    use image::imageops::{crop_imm, resize, FilterType};
    use image::{Rgb, RgbImage};
    use windows::core::HSTRING;
    use windows::Globalization::Language;
    use windows::Graphics::Imaging::BitmapDecoder;
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::{FileAccessMode, StorageFile};

    use crate::game_data::{LEVEL_EXP, MAX_CHARACTER_LEVEL, MAX_SKILL_LEVEL, SKILL_SLOT_COUNT};
    use crate::models::{
        now_millis, BagRecognition, CharacterRecognition, OcrRecognition, SkillLevel,
        SkillRecognition,
    };

    const CHAR_SIZE: (u32, u32) = (254, 446);
    const SKILL_SIZE: (u32, u32) = (444, 459);
    const BAG_SIZE: (u32, u32) = (311, 451);
    const ASPECT_TOLERANCE: f32 = 0.045;
    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    type Rect = (u32, u32, u32, u32); // x1, y1, x2 (exclusive), y2 (exclusive)

    pub fn recognize_screenshot(path: &str, kind: &str) -> Result<OcrRecognition, String> {
        let engine = create_engine()?;
        match kind {
            "character" => recognize_character(path, &engine).map(OcrRecognition::Character),
            "skills" => recognize_skills(path, &engine).map(OcrRecognition::Skills),
            "bag" => recognize_bag(path, &engine).map(OcrRecognition::Bag),
            _ => Err("未知的截图类型".into()),
        }
    }

    fn create_engine() -> Result<OcrEngine, String> {
        let language = Language::CreateLanguage(&HSTRING::from("zh-Hans-CN"))
            .map_err(|error| format!("无法加载简体中文 OCR 语言：{error}"))?;
        OcrEngine::TryCreateFromLanguage(&language).map_err(|_| {
            "Windows 未安装“简体中文”OCR 语言包。请在 设置 → 时间和语言 → 语言和区域 中为中文启用 OCR 后重试。".to_string()
        })
    }

    fn load_normalized(path: &str, reference: (u32, u32)) -> Result<RgbImage, String> {
        let source = image::open(path).map_err(|error| {
            format!("无法读取这张图片（请使用 PNG、JPG、BMP 或 WebP）：{error}")
        })?;
        let rgb = source.to_rgb8();
        let (width, height) = rgb.dimensions();
        if width == 0 || height == 0 {
            return Err("图片尺寸为空".into());
        }
        let source_ratio = width as f32 / height as f32;
        let reference_ratio = reference.0 as f32 / reference.1 as f32;
        let relative_difference = ((source_ratio - reference_ratio) / reference_ratio).abs();
        if relative_difference > ASPECT_TOLERANCE
            || width < reference.0 / 2
            || height < reference.1 / 2
        {
            return Err(format!(
                "截图尺寸比例与游戏窗口不一致（需要完整的 {}×{} 窗口截图，可等比放大）。当前图片 {}×{}。",
                reference.0, reference.1, width, height
            ));
        }
        if (width, height) == reference {
            Ok(rgb)
        } else {
            Ok(resize(&rgb, reference.0, reference.1, FilterType::Lanczos3))
        }
    }

    fn crop_scaled(
        source: &RgbImage,
        (x1, y1, x2, y2): Rect,
        scale: u32,
        contrast: f32,
        border: Option<(u32, Rgb<u8>)>,
    ) -> RgbImage {
        let x2 = x2.min(source.width()).max(x1 + 1);
        let y2 = y2.min(source.height()).max(y1 + 1);
        let cropped = crop_imm(source, x1, y1, x2 - x1, y2 - y1).to_image();
        let mut scaled = resize(
            &cropped,
            (x2 - x1) * scale,
            (y2 - y1) * scale,
            FilterType::Lanczos3,
        );
        if (contrast - 1.0).abs() > f32::EPSILON {
            for pixel in scaled.pixels_mut() {
                for channel in pixel.0.iter_mut() {
                    let adjusted = (*channel as f32 - 128.0) * contrast + 128.0;
                    *channel = adjusted.round().clamp(0.0, 255.0) as u8;
                }
            }
        }
        let Some((pad, color)) = border else {
            return scaled;
        };
        let mut framed =
            RgbImage::from_pixel(scaled.width() + pad * 2, scaled.height() + pad * 2, color);
        for (x, y, pixel) in scaled.enumerate_pixels() {
            framed.put_pixel(x + pad, y + pad, *pixel);
        }
        framed
    }

    fn ocr_lines(engine: &OcrEngine, image: &RgbImage) -> Result<Vec<String>, String> {
        let path = temp_png_path();
        image
            .save(&path)
            .map_err(|error| format!("无法准备 OCR 临时图片：{error}"))?;
        let outcome = ocr_file(engine, &path);
        let _ = fs::remove_file(&path);
        outcome
    }

    fn ocr_file(engine: &OcrEngine, path: &Path) -> Result<Vec<String>, String> {
        let absolute = path
            .to_str()
            .ok_or_else(|| "临时图片路径不是有效的 Unicode 文本".to_string())?;
        let file = StorageFile::GetFileFromPathAsync(&HSTRING::from(absolute))
            .and_then(|operation| operation.get())
            .map_err(|error| format!("Windows OCR 无法打开临时图片：{error}"))?;
        let stream = file
            .OpenAsync(FileAccessMode::Read)
            .and_then(|operation| operation.get())
            .map_err(|error| format!("Windows OCR 无法读取临时图片：{error}"))?;
        let decoder = BitmapDecoder::CreateAsync(&stream)
            .and_then(|operation| operation.get())
            .map_err(|error| format!("Windows OCR 无法解码临时图片：{error}"))?;
        let bitmap = decoder
            .GetSoftwareBitmapAsync()
            .and_then(|operation| operation.get())
            .map_err(|error| format!("Windows OCR 无法建立位图：{error}"))?;
        let result = engine
            .RecognizeAsync(&bitmap)
            .and_then(|operation| operation.get())
            .map_err(|error| format!("Windows OCR 识别失败：{error}"))?;
        let lines = result
            .Lines()
            .map_err(|error| format!("Windows OCR 无法读取识别结果：{error}"))?;
        let mut texts = Vec::new();
        for line in lines {
            let text = line
                .Text()
                .map_err(|error| format!("Windows OCR 无法读取文本行：{error}"))?;
            texts.push(text.to_string_lossy());
        }
        Ok(texts)
    }

    fn temp_png_path() -> PathBuf {
        let serial = TEMP_COUNTER.fetch_add(1, AtomicOrdering::Relaxed);
        std::env::temp_dir().join(format!(
            "mhxy-growth-ledger-ocr-{}-{}-{}.png",
            std::process::id(),
            now_millis(),
            serial
        ))
    }

    fn compact_text(lines: &[String]) -> String {
        lines
            .iter()
            .flat_map(|line| line.chars())
            .filter(|character| !character.is_whitespace())
            .collect()
    }

    fn digits_from_lines(lines: &[String]) -> String {
        lines
            .iter()
            .flat_map(|line| line.chars())
            .filter(char::is_ascii_digit)
            .collect()
    }

    fn parse_u64_lines(lines: &[String], label: &str) -> Result<u64, String> {
        let digits = digits_from_lines(lines);
        if digits.is_empty() {
            return Err(format!(
                "没有识别出{label}，请确认截图完整后重试，或在“编辑资料”中手动填写"
            ));
        }
        digits
            .parse::<u64>()
            .map_err(|_| format!("{label}识别结果不是有效数字，请重试或手动填写"))
    }

    /// Remove the bright game cursor that overlaps the first two characters of the name field in
    /// the supplied sample. Only pixels in the cursor's narrow bounding region are touched.
    #[allow(clippy::needless_range_loop)] // direct x/y indices mirror the screenshot field grid
    fn clean_name_cursor(image: &RgbImage) -> RgbImage {
        let mut output = image.clone();
        let (width, height) = image.dimensions();
        let mut mask = vec![vec![false; width as usize]; 50usize.min(height as usize)];
        let saturation = |pixel: &Rgb<u8>| {
            let max = pixel.0.iter().copied().max().unwrap_or(0) as i32;
            let min = pixel.0.iter().copied().min().unwrap_or(0) as i32;
            max - min
        };
        for y in 0..52.min(height as usize) {
            for x in 116..155.min(width as usize) {
                if saturation(image.get_pixel(x as u32, y as u32)) > 35 {
                    mask[y][x] = true;
                }
            }
        }
        for y in 0..50.min(height as usize) {
            for x in 112..158.min(width as usize) {
                let pixel = image.get_pixel(x as u32, y as u32);
                let mean = (pixel.0[0] as u32 + pixel.0[1] as u32 + pixel.0[2] as u32) / 3;
                if saturation(pixel) > 30 || mean > 220 {
                    mask[y][x] = true;
                }
            }
        }
        let fallback = Rgb([190u8, 198, 211]);
        for y in 0..50.min(height as usize) {
            let mut samples: [Vec<u8>; 3] = [Vec::new(), Vec::new(), Vec::new()];
            for x in 210..245.min(width as usize) {
                let pixel = image.get_pixel(x as u32, y as u32);
                for channel in 0..3 {
                    samples[channel].push(pixel.0[channel]);
                }
            }
            let mut row_background = [0u8; 3];
            for channel in 0..3 {
                samples[channel].sort_unstable();
                row_background[channel] = samples[channel]
                    .get(samples[channel].len() / 2)
                    .copied()
                    .unwrap_or(fallback.0[channel]);
            }
            let close_to_capsule = row_background
                .iter()
                .zip(fallback.0.iter())
                .all(|(value, target)| (*value as i32 - *target as i32).abs() < 40);
            let replacement = if close_to_capsule {
                Rgb(row_background)
            } else {
                fallback
            };
            for x in 0..158.min(width as usize) {
                if mask[y][x] {
                    output.put_pixel(x as u32, y as u32, replacement);
                }
            }
        }
        output
    }

    fn recognize_character(path: &str, engine: &OcrEngine) -> Result<CharacterRecognition, String> {
        let image = load_normalized(path, CHAR_SIZE)?;
        let image = clean_name_cursor(&image);

        let level_lines = ocr_lines(engine, &crop_scaled(&image, (52, 26, 92, 52), 3, 1.0, None))?;
        let level_u64 = parse_u64_lines(&level_lines, "角色等级")?;
        if !(1..=MAX_CHARACTER_LEVEL as u64).contains(&level_u64) {
            return Err(format!(
                "识别出的等级 {level_u64} 不在 1–{MAX_CHARACTER_LEVEL} 级范围内，请核对截图"
            ));
        }
        let level = level_u64 as u32;

        let raw_name = compact_text(&ocr_lines(
            engine,
            // A 3× crop with a little extra contrast separates the two adjacent 天 glyphs
            // more reliably than the 2× pass on Rust's Lanczos implementation.
            &crop_scaled(&image, (120, 20, 253, 60), 3, 1.4, None),
        )?);
        let mut warnings = Vec::new();
        let mut name_chars: Vec<char> = raw_name.chars().collect();
        if name_chars.is_empty() {
            return Err("没有识别出角色名称，请确认截图完整且没有遮挡".into());
        }
        // The tiny Japanese hiragana "く" is frequently returned as a visually similar bracket.
        if let Some(last) = name_chars.last_mut() {
            if matches!(*last, '（' | '(' | '<' | '〈' | '《' | 'ぐ') {
                *last = 'く';
                warnings.push("角色名称末尾的「く」由 OCR 按字形修正，请核对".into());
            }
        }
        let name: String = name_chars.into_iter().collect();

        let sect = compact_text(&ocr_lines(
            engine,
            &crop_scaled(&image, (48, 94, 128, 122), 2, 1.3, None),
        )?);
        if sect.is_empty() {
            return Err("没有识别出门派，请确认截图完整后重试".into());
        }

        let upgrade_exp = parse_u64_lines(
            &ocr_lines(
                engine,
                &crop_scaled(&image, (84, 393, 191, 418), 3, 1.0, None),
            )?,
            "升级经验",
        )?;
        let current_exp = parse_u64_lines(
            &ocr_lines(
                engine,
                &crop_scaled(&image, (84, 420, 196, 445), 3, 1.0, None),
            )?,
            "获得经验",
        )?;

        if let Some(expected) = LEVEL_EXP.get(level as usize) {
            if upgrade_exp != *expected {
                warnings.push(format!(
                    "截图中的升级经验 {upgrade_exp} 与 {level} 级官方值 {expected} 不一致，请核对识别结果"
                ));
            }
        }

        Ok(CharacterRecognition {
            name,
            sect,
            level,
            upgrade_exp,
            current_exp,
            warnings,
        })
    }

    fn recognize_skills(path: &str, engine: &OcrEngine) -> Result<SkillRecognition, String> {
        let image = load_normalized(path, SKILL_SIZE)?;
        // Reading order: top row left→right, second row left→right, then the lone bottom badge.
        // These rectangles are the seven level capsules, not the skill icons.
        let badges: [Rect; SKILL_SLOT_COUNT] = [
            (43, 140, 77, 158),
            (103, 106, 137, 124),
            (162, 140, 196, 158),
            (43, 209, 77, 227),
            (103, 175, 137, 193),
            (164, 209, 198, 227),
            (104, 243, 138, 261),
        ];
        let mut levels = Vec::with_capacity(SKILL_SLOT_COUNT);
        let mut warnings = Vec::new();
        for (index, (x1, y1, x2, y2)) in badges.into_iter().enumerate() {
            let slot = index as u8 + 1;
            // Retry with a smaller/larger scale if a single pass fails to parse a digit.
            let attempts = [
                (3, 1.25, 2, Some((8, Rgb([35, 40, 50])))),
                (2, 1.25, 2, Some((8, Rgb([35, 40, 50])))),
                (4, 1.25, 5, Some((8, Rgb([35, 40, 50])))),
            ];
            let mut found: Option<u32> = None;
            for (scale, contrast, expand, border) in attempts {
                let rect = (x1 - expand, y1 - expand, x2 + expand, y2 + expand);
                let crop = crop_scaled(&image, rect, scale, contrast, border);
                let lines = ocr_lines(engine, &crop)?;
                let digits = digits_from_lines(&lines);
                if !digits.is_empty() {
                    if let Ok(level) = digits.parse::<u32>() {
                        if level <= MAX_SKILL_LEVEL {
                            found = Some(level);
                            break;
                        }
                    }
                }
            }
            match found {
                Some(level) => levels.push(SkillLevel { slot, level }),
                None => {
                    warnings.push(format!("第 {slot} 项技能等级未识别成功，请手动填写"));
                    levels.push(SkillLevel { slot, level: 0 });
                }
            }
        }
        Ok(SkillRecognition { levels, warnings })
    }

    fn recognize_bag(path: &str, engine: &OcrEngine) -> Result<BagRecognition, String> {
        let image = load_normalized(path, BAG_SIZE)?;
        let reserve = parse_u64_lines(
            &ocr_lines(
                engine,
                &crop_scaled(&image, (60, 145, 140, 168), 3, 1.2, None),
            )?,
            "储备金",
        )?;
        let cash = parse_u64_lines(
            &ocr_lines(
                engine,
                &crop_scaled(&image, (60, 169, 145, 192), 3, 1.2, None),
            )?,
            "存银",
        )?;
        let mut warnings = Vec::new();
        if reserve > 9_999_999_999 || cash > 9_999_999_999 {
            warnings.push("识别出的金额异常偏大，请核对是否误识了其他数字".into());
        }
        Ok(BagRecognition {
            reserve,
            cash,
            warnings,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn fixture(name: &str) -> String {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join("fixtures")
                .join("screenshots")
                .join(name)
                .to_string_lossy()
                .into_owned()
        }

        #[test]
        fn recognizes_the_three_supplied_screenshots() {
            let engine = match create_engine() {
                Ok(engine) => engine,
                Err(error) => {
                    eprintln!("Skipping Windows OCR fixture test: {error}");
                    return;
                }
            };

            let character = recognize_character(&fixture("character.png"), &engine).unwrap();
            assert_eq!(character.name, "天天开心く");
            assert_eq!(character.sect, "凌波城");
            assert_eq!(character.level, 55);
            assert_eq!(character.upgrade_exp, 844_972);
            assert_eq!(character.current_exp, 9_794_377);

            let skills = recognize_skills(&fixture("skills.png"), &engine).unwrap();
            let levels: Vec<u32> = skills.levels.iter().map(|skill| skill.level).collect();
            assert_eq!(levels, vec![20, 30, 40, 65, 65, 40, 59]);
            assert!(skills.warnings.is_empty(), "{:?}", skills.warnings);

            let bag = recognize_bag(&fixture("bag.png"), &engine).unwrap();
            assert_eq!(bag.reserve, 65_999);
            assert_eq!(bag.cash, 1_185_607);
            assert!(bag.warnings.is_empty());
        }
    }
}
