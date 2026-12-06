//! Runtime TrueType font rasterization and a compact RGBA glyph atlas.
//!
//! No font binary is embedded or redistributed by this module. A platform font
//! or an app-provided, appropriately licensed TTF is loaded at runtime.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use fontdue::{Font, FontSettings};

use super::{
    frame::{TextAlign, UvRect},
    texture::TextureData,
};

pub const FONT_ATLAS_TEXTURE_KEY: &str = "__htah_font";
const FONT_PIXEL_SIZE: f32 = 40.0;
const ATLAS_WIDTH: u32 = 1024;
const ATLAS_HEIGHT: u32 = 1536;
const ATLAS_PADDING: u32 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontGlyph {
    /// Atlas UV is absent for whitespace and zero-area glyphs.
    pub uv: Option<UvRect>,
    pub size: [f32; 2],
    /// Offset from the pen and baseline, in font raster pixels.
    pub bearing: [f32; 2],
    pub advance: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphQuad {
    /// Logical destination rectangle: x, y, width, height.
    pub destination: [f32; 4],
    pub uv: UvRect,
}

#[derive(Clone, Debug)]
pub struct FontAtlas {
    texture: TextureData,
    glyphs: HashMap<char, FontGlyph>,
    pixel_size: f32,
    line_height: f32,
    source: Option<PathBuf>,
}

impl FontAtlas {
    /// Rasterize the printable Latin, Vietnamese, combining-mark and punctuation
    /// codepoints used by the legacy game into one alpha-masked RGBA atlas.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let font = Font::from_bytes(bytes, FontSettings::default())
            .map_err(|error| format!("Failed to parse TrueType/OpenType font: {error}"))?;
        let missing = missing_vietnamese_glyphs(&font);
        if !missing.is_empty() {
            let missing: String = missing
                .iter()
                .map(|character| format!("U+{:04X} '{}'", *character as u32, character))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!(
                "Font does not cover the Vietnamese UI character set: {missing}"
            ));
        }

        let line_metrics = font.horizontal_line_metrics(FONT_PIXEL_SIZE);
        let line_height = line_metrics
            .map(|metrics| (metrics.ascent - metrics.descent + metrics.line_gap).max(1.0))
            .unwrap_or(FONT_PIXEL_SIZE * 1.25);

        let mut rgba = vec![0_u8; TextureData::expected_rgba8_len(ATLAS_WIDTH, ATLAS_HEIGHT)?];
        let mut glyphs = HashMap::new();
        let mut pen_x = ATLAS_PADDING;
        let mut pen_y = ATLAS_PADDING;
        let mut row_height = 0_u32;

        for character in supported_characters() {
            // fontdue uses glyph index zero for a missing character. Do not
            // rasterize that .notdef box into the atlas: glyph() will use '?'.
            if font.lookup_glyph_index(character) == 0 {
                continue;
            }
            let (metrics, bitmap) = font.rasterize(character, FONT_PIXEL_SIZE);
            let width = u32::try_from(metrics.width)
                .map_err(|_| "Font glyph width exceeds atlas limits".to_owned())?;
            let height = u32::try_from(metrics.height)
                .map_err(|_| "Font glyph height exceeds atlas limits".to_owned())?;

            let uv = if width == 0 || height == 0 {
                None
            } else {
                if pen_x + width + ATLAS_PADDING > ATLAS_WIDTH {
                    pen_x = ATLAS_PADDING;
                    pen_y = pen_y
                        .checked_add(row_height + ATLAS_PADDING)
                        .ok_or_else(|| "Font atlas row position overflowed".to_owned())?;
                    row_height = 0;
                }
                if pen_y + height + ATLAS_PADDING > ATLAS_HEIGHT {
                    return Err(format!(
                        "Font atlas is full while packing U+{:04X}; increase atlas dimensions",
                        character as u32
                    ));
                }

                let expected_bitmap_len = (width as usize)
                    .checked_mul(height as usize)
                    .ok_or_else(|| "Font glyph bitmap size overflowed".to_owned())?;
                if bitmap.len() != expected_bitmap_len {
                    return Err(format!(
                        "Font rasterizer returned {} bytes for a {width}x{height} glyph",
                        bitmap.len()
                    ));
                }

                for row in 0..height as usize {
                    for column in 0..width as usize {
                        let alpha = bitmap[row * width as usize + column];
                        let pixel_index = (((pen_y as usize + row) * ATLAS_WIDTH as usize)
                            + pen_x as usize
                            + column)
                            * 4;
                        rgba[pixel_index] = 255;
                        rgba[pixel_index + 1] = 255;
                        rgba[pixel_index + 2] = 255;
                        rgba[pixel_index + 3] = alpha;
                    }
                }

                let region = UvRect::new(
                    [
                        pen_x as f32 / ATLAS_WIDTH as f32,
                        pen_y as f32 / ATLAS_HEIGHT as f32,
                    ],
                    [
                        (pen_x + width) as f32 / ATLAS_WIDTH as f32,
                        (pen_y + height) as f32 / ATLAS_HEIGHT as f32,
                    ],
                );
                pen_x = pen_x
                    .checked_add(width + ATLAS_PADDING)
                    .ok_or_else(|| "Font atlas column position overflowed".to_owned())?;
                row_height = row_height.max(height);
                Some(region)
            };

            glyphs.insert(
                character,
                FontGlyph {
                    uv,
                    size: [width as f32, height as f32],
                    bearing: [metrics.xmin as f32, metrics.ymin as f32],
                    advance: metrics.advance_width,
                },
            );
        }

        let texture = TextureData::from_rgba8(ATLAS_WIDTH, ATLAS_HEIGHT, rgba)?;
        Ok(Self {
            texture,
            glyphs,
            pixel_size: FONT_PIXEL_SIZE,
            line_height,
            source: None,
        })
    }

    /// Load a font explicitly. The caller remains responsible for font licensing.
    pub fn load_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let bytes = fs::read(path)
            .map_err(|error| format!("Failed to read font '{}': {error}", path.display()))?;
        let mut atlas = Self::from_bytes(&bytes)?;
        atlas.source = Some(path.to_path_buf());
        Ok(atlas)
    }

    /// Find a usable system font or an app-bundled font at a conventional path.
    ///
    /// Android normally exposes Roboto at /system/fonts. On iOS, ship an
    /// appropriately licensed TTF in assets/fonts and it will be picked up
    /// from the bundle-relative candidate.
    pub fn load_platform_default() -> Result<Self, String> {
        let mut candidates = Vec::<PathBuf>::new();
        if let Some(path) = std::env::var_os("HTAH_FONT_PATH") {
            candidates.push(PathBuf::from(path));
        }
        candidates.extend(platform_font_candidates().into_iter().map(PathBuf::from));

        let mut failures = Vec::new();
        for path in candidates {
            if !path.is_file() {
                continue;
            }
            match Self::load_file(&path) {
                Ok(atlas) => return Ok(atlas),
                Err(error) => failures.push(error),
            }
        }

        if failures.is_empty() {
            Err("No supported font file found. Set HTAH_FONT_PATH or bundle a font under assets/fonts/.".to_owned())
        } else {
            Err(failures.join("; "))
        }
    }

    pub fn texture_data(&self) -> &TextureData {
        &self.texture
    }

    pub fn source(&self) -> Option<&Path> {
        self.source.as_deref()
    }

    pub fn glyph(&self, character: char) -> Option<&FontGlyph> {
        self.glyphs
            .get(&character)
            .or_else(|| self.glyphs.get(&'?'))
    }

    pub fn line_height(&self) -> f32 {
        self.line_height
    }

    pub fn measure_text(&self, text: &str, font_size: f32) -> [f32; 2] {
        if !font_size.is_finite() || font_size <= 0.0 {
            return [0.0, 0.0];
        }
        let scale = font_size / self.pixel_size;
        let max_width = text
            .split('\n')
            .map(|line| self.line_width(line))
            .fold(0.0_f32, f32::max);
        let line_count = text.split('\n').count().max(1);
        [
            max_width * scale,
            self.line_height * scale * line_count as f32,
        ]
    }

    /// Layout rasterized glyphs with per-line alignment and baseline metrics.
    /// Precomposed Vietnamese characters and decomposed combining marks are
    /// both kept as Unicode scalar values; the font supplies their outlines.
    pub fn layout_text(
        &self,
        text: &str,
        position: [f32; 2],
        font_size: f32,
        alignment: TextAlign,
    ) -> Vec<GlyphQuad> {
        if !position.iter().all(|value| value.is_finite())
            || !font_size.is_finite()
            || font_size <= 0.0
        {
            return Vec::new();
        }

        let scale = font_size / self.pixel_size;
        let mut output = Vec::new();
        for (line_index, line) in text.split('\n').enumerate() {
            let line_width = self.line_width(line) * scale;
            let mut pen_x = match alignment {
                TextAlign::Left => position[0],
                TextAlign::Center => position[0] - line_width * 0.5,
                TextAlign::Right => position[0] - line_width,
            };
            let baseline = position[1] + line_index as f32 * self.line_height * scale;

            let mut previous_base_x = pen_x;
            for character in line.chars() {
                let Some(glyph) = self.glyph(character) else {
                    continue;
                };
                let glyph_pen_x = if is_combining_mark(character) {
                    previous_base_x
                } else {
                    previous_base_x = pen_x;
                    pen_x
                };
                if let Some(uv) = glyph.uv {
                    let width = glyph.size[0] * scale;
                    let height = glyph.size[1] * scale;
                    if width > 0.0 && height > 0.0 {
                        output.push(GlyphQuad {
                            destination: [
                                glyph_pen_x + glyph.bearing[0] * scale,
                                baseline - (glyph.bearing[1] + glyph.size[1]) * scale,
                                width,
                                height,
                            ],
                            uv,
                        });
                    }
                }
                if !is_combining_mark(character) {
                    pen_x += glyph.advance * scale;
                }
            }
        }
        output
    }

    fn line_width(&self, line: &str) -> f32 {
        let mut width = 0.0;
        for character in line.chars() {
            if let Some(glyph) = self.glyph(character) {
                if !is_combining_mark(character) {
                    width += glyph.advance;
                }
            }
        }
        width
    }
}

fn platform_font_candidates() -> &'static [&'static str] {
    #[cfg(target_os = "android")]
    {
        &[
            "assets/fonts/HTAH-Regular.ttf",
            "/system/fonts/NotoSansVietnamese-Regular.ttf",
            "/system/fonts/NotoSansVietnamese-VF.ttf",
            "/system/fonts/NotoSans-Regular.ttf",
            "/system/fonts/NotoSans-VF.ttf",
            "/system/fonts/Roboto-Regular.ttf",
        ]
    }
    #[cfg(target_os = "ios")]
    {
        &["assets/fonts/HTAH-Regular.ttf", "assets/HTAH-Regular.ttf"]
    }
    #[cfg(target_os = "windows")]
    {
        &[
            "assets/fonts/HTAH-Regular.ttf",
            "C:\\Windows\\Fonts\\arial.ttf",
        ]
    }
    #[cfg(target_os = "macos")]
    {
        &[
            "assets/fonts/HTAH-Regular.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
        ]
    }
    #[cfg(all(
        unix,
        not(any(target_os = "android", target_os = "ios", target_os = "macos"))
    ))]
    {
        &[
            "assets/fonts/HTAH-Regular.ttf",
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation2/LiberationSans-Regular.ttf",
        ]
    }
    #[cfg(not(any(unix, target_os = "windows", target_os = "macos", target_os = "ios")))]
    {
        &["assets/fonts/HTAH-Regular.ttf"]
    }
}

fn supported_characters() -> Vec<char> {
    let mut characters = Vec::new();
    for range in [
        0x0020..=0x007E,
        0x00A0..=0x00FF,
        0x0100..=0x024F,
        0x0300..=0x036F,
        0x1E00..=0x1EFF,
        0x2000..=0x206F,
    ] {
        characters.extend(range.filter_map(char::from_u32));
    }
    characters.sort_unstable();
    characters.dedup();
    characters
}

/// Every precomposed character in the Vietnamese alphabet, including all
/// tone marks and the breve/circumflex/horn variants. A candidate font must
/// cover this inventory before it can be used for the game's UI.
const REQUIRED_VIETNAMESE_GLYPHS: &str = concat!(
    "Đđ",
    "AaÀÁẢÃẠĂẮẰẲẴẶÂẤẦẨẪẬ",
    "aàáảãạăắằẳẵặâấầẩẫậ",
    "EeÈÉẺẼẸÊẾỀỂỄỆ",
    "eèéẻẽẹêếềểễệ",
    "IiÌÍỈĨỊ",
    "iìíỉĩị",
    "OoÒÓỎÕỌÔỐỒỔỖỘƠỚỜỞỠỢ",
    "oòóỏõọôốồổỗộơớờởỡợ",
    "UuÙÚỦŨỤƯỨỪỬỮỰ",
    "uùúủũụưứừửữự",
    "YyỲÝỶỸỴ",
    "yỳýỷỹỵ",
);

fn missing_vietnamese_glyphs(font: &Font) -> Vec<char> {
    REQUIRED_VIETNAMESE_GLYPHS
        .chars()
        .filter(|character| font.lookup_glyph_index(*character) == 0)
        .collect()
}

fn is_combining_mark(character: char) -> bool {
    matches!(character as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_atlas() -> FontAtlas {
        let mut glyphs = HashMap::new();
        let uv = UvRect::new([0.0, 0.0], [1.0, 1.0]);
        for (character, advance) in [
            ('?', 10.0),
            ('T', 12.0),
            ('i', 5.0),
            ('ế', 12.0),
            ('Đ', 13.0),
            ('\u{0301}', 0.0),
        ] {
            glyphs.insert(
                character,
                FontGlyph {
                    uv: (character != ' ').then_some(uv),
                    size: [8.0, 12.0],
                    bearing: [0.0, 0.0],
                    advance,
                },
            );
        }
        FontAtlas {
            texture: TextureData::from_rgba8(1, 1, vec![255; 4]).unwrap(),
            glyphs,
            pixel_size: FONT_PIXEL_SIZE,
            line_height: 48.0,
            source: None,
        }
    }

    #[test]
    fn character_set_includes_vietnamese_precomposed_and_combining_marks() {
        let characters = supported_characters();
        for character in [
            'Đ', 'đ', 'ấ', 'Ế', 'ệ', 'ợ', 'Ỹ', 'ỹ', '\u{0301}', '\u{0323}',
        ] {
            assert!(characters.contains(&character), "missing {character}");
        }
    }

    #[test]
    fn required_vietnamese_inventory_includes_all_tone_and_vowel_forms() {
        let glyphs: Vec<char> = REQUIRED_VIETNAMESE_GLYPHS.chars().collect();
        assert!(glyphs.contains(&'ế'));
        assert!(glyphs.contains(&'ệ'));
        assert!(glyphs.contains(&'ủ'));
        assert!(glyphs.contains(&'ỷ'));
        assert!(glyphs.contains(&'Đ'));
        assert!(glyphs.contains(&'Ỹ'));
        assert!(glyphs.contains(&'ắ'));
        assert!(glyphs.contains(&'ờ'));
    }

    #[test]
    fn measurement_uses_real_advances_and_multiline_height() {
        let atlas = test_atlas();
        assert_eq!(atlas.measure_text("Ti", 20.0), [8.5, 24.0]);
        assert_eq!(atlas.measure_text("Đ\nế", 20.0), [6.5, 48.0]);
        assert_eq!(atlas.measure_text("Ti", 0.0), [0.0, 0.0]);
    }

    #[test]
    fn centered_text_layout_centers_each_line_and_keeps_combining_marks_over_base() {
        let atlas = test_atlas();
        let quads = atlas.layout_text("Ti\nĐế", [100.0, 30.0], 40.0, TextAlign::Center);
        assert_eq!(quads.len(), 4);
        assert!((quads[0].destination[0] - 91.5).abs() < 0.01);
        assert!((quads[2].destination[0] - 87.5).abs() < 0.01);

        let decomposed = atlas.layout_text("i\u{0301}", [0.0, 30.0], 40.0, TextAlign::Left);
        assert_eq!(decomposed.len(), 2);
        assert_eq!(decomposed[0].destination[0], decomposed[1].destination[0]);
    }

    #[test]
    fn right_aligned_text_ends_at_its_requested_x_coordinate() {
        let atlas = test_atlas();
        let quads = atlas.layout_text("Ti", [100.0, 30.0], 40.0, TextAlign::Right);
        assert_eq!(quads.len(), 2);
        let expected_start = 100.0 - (12.0 + 5.0) * (40.0 / 40.0);
        assert!((quads[0].destination[0] - expected_start).abs() < 0.01);
        assert!((quads[1].destination[0] - (expected_start + 12.0 * (40.0 / 40.0))).abs() < 0.01);
    }

    #[test]
    fn available_system_font_builds_a_vietnamese_atlas() {
        // Desktop CI images normally provide DejaVu/Noto. Platforms without an
        // accessible system font still compile and use the explicit bitmap fallback.
        let Ok(atlas) = FontAtlas::load_platform_default() else {
            return;
        };
        assert!(atlas.texture_data().width >= 512);
        assert!(atlas.texture_data().height >= 512);
        for character in REQUIRED_VIETNAMESE_GLYPHS.chars() {
            assert!(
                atlas.glyphs.contains_key(&character),
                "accepted font atlas is missing Vietnamese glyph {character}"
            );
        }
        assert!(!atlas
            .layout_text(
                "Tiếng Việt: Chiến Binh, Cung Thủ, Pháp Sĩ, Triệu Hồi Sĩ, Thần Hủy Diệt, Đấng Tối Cao",
                [0.0, 40.0],
                20.0,
                TextAlign::Left
            )
            .is_empty());
        assert!(!atlas
            .layout_text("Hồi sinh quái vật", [0.0, 40.0], 20.0, TextAlign::Left)
            .is_empty());
    }

    #[test]
    fn invalid_layout_inputs_are_rejected() {
        let atlas = test_atlas();
        assert!(atlas
            .layout_text("Việt", [f32::NAN, 0.0], 20.0, TextAlign::Left)
            .is_empty());
        assert!(atlas
            .layout_text("Việt", [0.0, 0.0], f32::INFINITY, TextAlign::Left)
            .is_empty());
    }
}
