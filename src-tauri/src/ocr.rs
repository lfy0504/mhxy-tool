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
        SkillRecognition, AVATAR_DATA_URL_PREFIX,
    };

    const CHAR_SIZE: (u32, u32) = (254, 446);
    // The five skill-panel fixtures range from 444×459 to 452×462. Normalising them
    // to one slightly larger reference lets the light level capsules be located from
    // their pixels instead of relying on one version's exact offsets.
    const SKILL_SIZE: (u32, u32) = (450, 460);
    const BAG_SIZE: (u32, u32) = (311, 451);
    /// Character portrait frame inside the normalised 道具行囊 window.
    const BAG_AVATAR_RECT: Rect = (43, 24, 158, 139);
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
        // Select the decoder from the file signature instead of its extension. Files received
        // via chat/download may have no extension, and a renamed JPG/PNG can still be decoded.
        let source = image::ImageReader::open(path)
            .and_then(|reader| reader.with_guessed_format())
            .map_err(|error| format!("无法打开这张图片：{error}"))?
            .decode()
            .map_err(|error| {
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
        const CURSOR_ROWS: usize = 52;
        let mut mask = vec![vec![false; width as usize]; CURSOR_ROWS.min(height as usize)];
        let saturation = |pixel: &Rgb<u8>| {
            let max = pixel.0.iter().copied().max().unwrap_or(0) as i32;
            let min = pixel.0.iter().copied().min().unwrap_or(0) as i32;
            max - min
        };
        for y in 0..CURSOR_ROWS.min(height as usize) {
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

        // Wider than the reference panel's capsule so slightly narrower 251×449 captures
        // (where the level capsule sits a few pixels further left) keep both digits.
        let level_lines = ocr_lines(engine, &crop_scaled(&image, (46, 26, 94, 52), 3, 1.0, None))?;
        let level_u64 = parse_u64_lines(&level_lines, "角色等级")?;
        if !(1..=MAX_CHARACTER_LEVEL as u64).contains(&level_u64) {
            return Err(format!(
                "识别出的等级 {level_u64} 不在 1–{MAX_CHARACTER_LEVEL} 级范围内，请核对截图"
            ));
        }
        let level = level_u64 as u32;

        let raw_name = compact_text(&ocr_lines(
            engine,
            // Crop the capsule tightly. A 3× pass with extra contrast separates all five
            // name glyphs on the 251×449 and 264×460 captures; the older 2×/1.6 pass
            // dropped 「如」 on the 264×460 image and turned it into 「月月意」.
            &crop_scaled(&image, (132, 20, 250, 58), 3, 2.0, None),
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
                &crop_scaled(&image, (74, 391, 195, 419), 3, 1.0, None),
            )?,
            "升级经验",
        )?;
        let current_exp = parse_u64_lines(
            &ocr_lines(
                engine,
                &crop_scaled(&image, (74, 418, 198, 446), 3, 1.0, None),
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

    /// The seven light level capsules are the only small, bright, rectangular
    /// components in the upper-left skill area. Locate them in the normalised image and
    /// assign each to a visual slot by its centre. This tolerates the few-pixel layout
    /// differences between the old 444×459 panel and the supplied 445–452px panels.
    #[allow(clippy::needless_range_loop)]
    fn locate_skill_badges(image: &RgbImage) -> [Option<Rect>; SKILL_SLOT_COUNT] {
        const REGION_X1: u32 = 20;
        const REGION_Y1: u32 = 70;
        const REGION_X2: u32 = 230;
        const REGION_Y2: u32 = 290;
        // Reference centres in visual reading order. Each capsule stays within a few pixels
        // of its centre when a different panel width is scaled to SKILL_SIZE.
        const CENTRES: [(f32, f32); SKILL_SLOT_COUNT] = [
            (63.0, 149.0),  // 1 left-top
            (123.0, 115.0), // 2 top-centre
            (183.0, 149.0), // 3 right-top
            (63.0, 218.0),  // 4 left-middle
            (123.0, 183.0), // 5 centre-middle
            (184.0, 218.0), // 6 right-middle
            (125.0, 252.0), // 7 centre-bottom
        ];

        let x1 = REGION_X1.min(image.width());
        let y1 = REGION_Y1.min(image.height());
        let x2 = REGION_X2.min(image.width());
        let y2 = REGION_Y2.min(image.height());
        let width = x2.saturating_sub(x1) as usize;
        let height = y2.saturating_sub(y1) as usize;
        let mut seen = vec![false; width * height];
        let mut located: [Option<Rect>; SKILL_SLOT_COUNT] = [None; SKILL_SLOT_COUNT];
        if width == 0 || height == 0 {
            return located;
        }
        let is_bright = |x: usize, y: usize| {
            let pixel = image.get_pixel(x1 + x as u32, y1 + y as u32);
            pixel.0.iter().all(|channel| *channel > 130)
        };

        for y in 0..height {
            for x in 0..width {
                let start = y * width + x;
                if seen[start] || !is_bright(x, y) {
                    continue;
                }
                seen[start] = true;
                let mut stack = vec![(x, y)];
                let mut count = 0usize;
                let mut min_x = x;
                let mut max_x = x;
                let mut min_y = y;
                let mut max_y = y;
                while let Some((cx, cy)) = stack.pop() {
                    count += 1;
                    min_x = min_x.min(cx);
                    max_x = max_x.max(cx);
                    min_y = min_y.min(cy);
                    max_y = max_y.max(cy);
                    for (nx, ny) in [
                        (cx.wrapping_sub(1), cy),
                        (cx + 1, cy),
                        (cx, cy.wrapping_sub(1)),
                        (cx, cy + 1),
                    ] {
                        if nx >= width || ny >= height {
                            continue;
                        }
                        let next = ny * width + nx;
                        if !seen[next] && is_bright(nx, ny) {
                            seen[next] = true;
                            stack.push((nx, ny));
                        }
                    }
                }
                let badge_width = max_x - min_x + 1;
                let badge_height = max_y - min_y + 1;
                if !(250..=700).contains(&count)
                    || !(25..=45).contains(&badge_width)
                    || !(12..=25).contains(&badge_height)
                {
                    continue;
                }
                let rect: Rect = (
                    x1 + min_x as u32,
                    y1 + min_y as u32,
                    x1 + max_x as u32 + 1,
                    y1 + max_y as u32 + 1,
                );
                let centre_x = (rect.0 + rect.2) as f32 / 2.0;
                let centre_y = (rect.1 + rect.3) as f32 / 2.0;
                let nearest = CENTRES
                    .iter()
                    .enumerate()
                    .min_by(|(_, left), (_, right)| {
                        let left_distance =
                            (left.0 - centre_x).powi(2) + (left.1 - centre_y).powi(2);
                        let right_distance =
                            (right.0 - centre_x).powi(2) + (right.1 - centre_y).powi(2);
                        left_distance.total_cmp(&right_distance)
                    })
                    .map(|(index, _)| index)
                    .unwrap_or(0);
                if located[nearest].is_none() {
                    located[nearest] = Some(rect);
                }
            }
        }
        located
    }

    fn recognize_skills(path: &str, engine: &OcrEngine) -> Result<SkillRecognition, String> {
        let image = load_normalized(path, SKILL_SIZE)?;
        let badges = locate_skill_badges(&image);
        if badges.iter().all(Option::is_none) {
            return Err(
                "没有找到 7 个技能等级框，请确认上传的是完整的“主技能”面板截图后重试".into(),
            );
        }
        let mut levels = Vec::with_capacity(SKILL_SLOT_COUNT);
        let mut warnings = Vec::new();
        for (index, badge) in badges.into_iter().enumerate() {
            let slot = index as u8 + 1;
            let Some((x1, y1, x2, y2)) = badge else {
                warnings.push(format!("第 {slot} 项技能等级未识别成功，请手动填写"));
                levels.push(SkillLevel { slot, level: 0 });
                continue;
            };
            // Retry with a smaller/larger scale if a single pass fails to parse a digit.
            let attempts = [
                (3, 1.25, 2, Some((8, Rgb([35, 40, 50])))),
                (2, 1.25, 2, Some((8, Rgb([35, 40, 50])))),
                (4, 1.25, 5, Some((8, Rgb([35, 40, 50])))),
                (2, 1.25, 5, Some((8, Rgb([35, 40, 50])))),
                (3, 1.0, 0, Some((8, Rgb([35, 40, 50])))),
                (4, 1.0, 5, Some((8, Rgb([35, 40, 50])))),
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

    fn extract_avatar(image: &RgbImage) -> Result<String, String> {
        let (x1, y1, x2, y2) = BAG_AVATAR_RECT;
        if x2 > image.width() || y2 > image.height() || x1 >= x2 || y1 >= y2 {
            return Err("截图尺寸不足，无法提取头像".into());
        }
        let portrait = crop_imm(image, x1, y1, x2 - x1, y2 - y1).to_image();
        let mut png = Vec::new();
        portrait
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .map_err(|error| format!("无法编码头像图片：{error}"))?;
        Ok(format!("{AVATAR_DATA_URL_PREFIX}{}", base64_encode(&png)))
    }

    /// Minimal standard (padded) base64 encoder for the portrait PNG data URL.
    fn base64_encode(bytes: &[u8]) -> String {
        const ALPHABET: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut encoded = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let first = chunk[0] as u32;
            let second = chunk.get(1).copied().unwrap_or(0) as u32;
            let third = chunk.get(2).copied().unwrap_or(0) as u32;
            let triple = (first << 16) | (second << 8) | third;
            encoded.push(ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
            encoded.push(ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
            encoded.push(if chunk.len() > 1 {
                ALPHABET[((triple >> 6) & 0x3F) as usize] as char
            } else {
                '='
            });
            encoded.push(if chunk.len() > 2 {
                ALPHABET[(triple & 0x3F) as usize] as char
            } else {
                '='
            });
        }
        encoded
    }

    /// Windows OCR drops text lines that contain only one character, so a value such as
    /// 「存银 0」 comes back as an empty result. Repeating the leading digit cell three times
    /// side by side gives the engine enough glyphs to read; identical digits collapse back to
    /// the single original digit. Multi-digit values never need this fallback.
    fn ocr_single_digit_fallback(
        engine: &OcrEngine,
        image: &RgbImage,
        rect: Rect,
    ) -> Result<Option<u64>, String> {
        let x1 = rect.0;
        let y1 = rect.1 + 1;
        let width = 30.min(image.width().saturating_sub(x1));
        let height = 21.min(image.height().saturating_sub(y1));
        if width == 0 || height == 0 {
            return Ok(None);
        }
        let cell = crop_imm(image, x1, y1, width, height).to_image();
        let mut tiled = RgbImage::new(width * 3, height);
        for copy in 0..3 {
            image::imageops::replace(&mut tiled, &cell, (copy * width) as i64, 0);
        }
        let scaled = resize(
            &tiled,
            tiled.width() * 3,
            tiled.height() * 3,
            FilterType::Lanczos3,
        );
        let digits = digits_from_lines(&ocr_lines(engine, &scaled)?);
        let mut chars = digits.chars();
        let Some(first) = chars.next() else {
            return Ok(None);
        };
        if chars.all(|character| character == first) {
            return Ok(first.to_digit(10).map(u64::from));
        }
        Ok(None)
    }

    fn parse_amount(
        engine: &OcrEngine,
        image: &RgbImage,
        rect: Rect,
        label: &str,
    ) -> Result<u64, String> {
        // Several passes guard against occasional dropped digits (e.g. 「337251」 read as
        // 「3312」 at one scale); keep the candidate with the most digits.
        let mut best_digits: Option<String> = None;
        for (scale, contrast) in [(4, 1.2), (3, 1.0), (3, 1.2)] {
            let lines = ocr_lines(engine, &crop_scaled(image, rect, scale, contrast, None))?;
            let digits = digits_from_lines(&lines);
            if digits.is_empty() {
                continue;
            }
            if best_digits
                .as_ref()
                .map_or(true, |best| digits.len() > best.len())
            {
                best_digits = Some(digits);
            }
        }
        if let Some(digits) = best_digits {
            return digits
                .parse::<u64>()
                .map_err(|_| format!("{label}识别结果不是有效数字，请重试或手动填写"));
        }
        if let Some(single) = ocr_single_digit_fallback(engine, image, rect)? {
            return Ok(single);
        }
        Err(format!(
            "没有识别出{label}，请确认截图完整后重试，或在“编辑资料”中手动填写"
        ))
    }

    fn recognize_bag(path: &str, engine: &OcrEngine) -> Result<BagRecognition, String> {
        let image = load_normalized(path, BAG_SIZE)?;
        let reserve = parse_amount(engine, &image, (60, 145, 140, 168), "储备金")?;
        let cash = parse_amount(engine, &image, (60, 169, 145, 192), "存银")?;
        let mut warnings = Vec::new();
        if reserve > 9_999_999_999 || cash > 9_999_999_999 {
            warnings.push("识别出的金额异常偏大，请核对是否误识了其他数字".into());
        }
        let avatar = match extract_avatar(&image) {
            Ok(data_url) => Some(data_url),
            Err(error) => {
                warnings.push(format!(
                    "金额已识别，但头像未能提取（{error}），可重新粘贴行囊截图"
                ));
                None
            }
        };
        Ok(BagRecognition {
            reserve,
            cash,
            avatar,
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
            let avatar = bag.avatar.as_deref().expect("portrait extracted from bag");
            assert!(avatar.starts_with("data:image/png;base64,"));
            let png = decode_base64(&avatar["data:image/png;base64,".len()..]).unwrap();
            let portrait = image::load_from_memory(&png).unwrap();
            assert_eq!((portrait.width(), portrait.height()), (115, 115));
            assert!(bag.warnings.is_empty());
        }

        #[test]
        fn base64_encoder_matches_standard_padding() {
            assert_eq!(base64_encode(b""), "");
            assert_eq!(base64_encode(b"M"), "TQ==");
            assert_eq!(base64_encode(b"Ma"), "TWE=");
            assert_eq!(base64_encode(b"Man"), "TWFu");
            assert_eq!(base64_encode(b"hello world"), "aGVsbG8gd29ybGQ=");
        }

        #[test]
        fn extracts_a_plain_png_portrait_from_bag_image() {
            let image = load_normalized(&fixture("bag.png"), BAG_SIZE).unwrap();
            let avatar = extract_avatar(&image).unwrap();
            let prefix = "data:image/png;base64,";
            assert!(avatar.starts_with(prefix));
            let png = decode_base64(&avatar[prefix.len()..]).unwrap();
            let portrait = image::load_from_memory(&png).unwrap().to_rgb8();
            assert_eq!((portrait.width(), portrait.height()), (115, 115));
        }

        fn decode_base64(text: &str) -> Result<Vec<u8>, String> {
            let value = |byte: u8| -> Option<u32> {
                match byte {
                    b'A'..=b'Z' => Some((byte - b'A') as u32),
                    b'a'..=b'z' => Some((byte - b'a' + 26) as u32),
                    b'0'..=b'9' => Some((byte - b'0' + 52) as u32),
                    b'+' => Some(62),
                    b'/' => Some(63),
                    _ => None,
                }
            };
            if text.len() % 4 != 0 {
                return Err("length".into());
            }
            let mut out = Vec::new();
            for chunk in text.as_bytes().chunks(4) {
                let pad = chunk.iter().filter(|byte| **byte == b'=').count();
                if pad > 2 {
                    return Err("padding".into());
                }
                let mut triple = 0u32;
                for byte in &chunk[..4 - pad] {
                    triple = (triple << 6) | value(*byte).ok_or("alphabet")?;
                }
                triple <<= 6 * pad as u32;
                out.push((triple >> 16) as u8);
                if pad < 2 {
                    out.push((triple >> 8) as u8);
                }
                if pad < 1 {
                    out.push(triple as u8);
                }
            }
            Ok(out)
        }

        #[test]
        fn recognizes_the_narrower_character_capture() {
            let engine = match create_engine() {
                Ok(engine) => engine,
                Err(error) => {
                    eprintln!("Skipping Windows OCR fixture test: {error}");
                    return;
                }
            };

            // 251×449 capture whose cursor covers the 称谓 row instead of the name field,
            // with two 7-digit exp values. It used to panic in clean_name_cursor (mask had
            // 50 rows while the first pass looped to row 52) and clip leading digits.
            let character =
                recognize_character(&fixture("character_251x449.png"), &engine).unwrap();
            assert_eq!(character.name, "月月如意く");
            assert_eq!(character.sect, "化生寺");
            assert_eq!(character.level, 65);
            assert_eq!(character.upgrade_exp, 1_382_356);
            assert_eq!(character.current_exp, 2_057_436);
            assert!(
                character.warnings.iter().all(|w| w.contains("「く」")),
                "{:?}",
                character.warnings
            );
        }

        #[test]
        fn recognizes_264x460_capture_without_dropping_the_ru_glyph() {
            let engine = match create_engine() {
                Ok(engine) => engine,
                Err(error) => {
                    eprintln!("Skipping Windows OCR fixture test: {error}");
                    return;
                }
            };

            // The wider 264×460 capture used to return 「月月意く」 with the 2×/1.6 name pass.
            let character =
                recognize_character(&fixture("character_264x460.png"), &engine).unwrap();
            assert_eq!(character.name, "月月如意く");
            assert_eq!(character.sect, "化生寺");
            assert_eq!(character.level, 65);
            assert_eq!(character.upgrade_exp, 1_382_356);
            assert_eq!(character.current_exp, 5_567_429);
            assert!(
                character.warnings.iter().all(|w| w.contains("「く」")),
                "{:?}",
                character.warnings
            );
        }

        #[test]
        fn loads_images_by_content_when_extension_is_missing_or_wrong() {
            let bytes = fs::read(fixture("character.png")).unwrap();
            let base = std::env::temp_dir().join(format!(
                "mhxy-extensionless-test-{}-{}",
                std::process::id(),
                now_millis()
            ));
            let no_extension = base.clone();
            let wrong_extension = base.with_extension("jpg");
            fs::write(&no_extension, &bytes).unwrap();
            fs::write(&wrong_extension, &bytes).unwrap();

            for path in [&no_extension, &wrong_extension] {
                let image = load_normalized(path.to_str().unwrap(), CHAR_SIZE).unwrap();
                assert_eq!(image.dimensions(), CHAR_SIZE, "{}", path.display());
            }

            let _ = fs::remove_file(no_extension);
            let _ = fs::remove_file(wrong_extension);
        }

        #[test]
        fn recognizes_bag_with_zero_cash() {
            let engine = match create_engine() {
                Ok(engine) => engine,
                Err(error) => {
                    eprintln!("Skipping Windows OCR fixture test: {error}");
                    return;
                }
            };

            // Windows OCR returns no line for the isolated 「0」 in 存银; the bag flow has
            // to fall back to the tiled single-digit pass instead of failing the screenshot.
            let bag = recognize_bag(&fixture("bag_zero_cash.png"), &engine).unwrap();
            assert_eq!(bag.reserve, 337_251);
            assert_eq!(bag.cash, 0);
            assert!(bag
                .avatar
                .as_deref()
                .is_some_and(|avatar| avatar.starts_with("data:image/png;base64,")));
            assert!(bag.warnings.is_empty(), "{:?}", bag.warnings);
        }

        #[test]
        fn recognizes_the_four_new_sect_skill_panels() {
            let engine = match create_engine() {
                Ok(engine) => engine,
                Err(error) => {
                    eprintln!("Skipping Windows OCR fixture test: {error}");
                    return;
                }
            };
            // Values in screenshot reading order (slots 1–7), independently checked
            // against the supplied images. The panels differ by a few pixels in size.
            let cases = [
                ("skills_nver.png", vec![65, 20, 40, 51, 65, 50, 20]),
                ("skills_difu.png", vec![35, 65, 65, 50, 30, 55, 20]),
                ("skills_huasheng.png", vec![65, 65, 35, 50, 30, 60, 30]),
                ("skills_longgong.png", vec![65, 65, 40, 55, 35, 30, 40]),
            ];
            for (name, expected) in cases {
                let skills = recognize_skills(&fixture(name), &engine)
                    .unwrap_or_else(|error| panic!("{name}: {error}"));
                let levels: Vec<u32> = skills.levels.iter().map(|skill| skill.level).collect();
                assert_eq!(levels, expected, "{name}");
                assert!(skills.warnings.is_empty(), "{name}: {:?}", skills.warnings);
            }
        }
    }
}
