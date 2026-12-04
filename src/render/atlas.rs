//! Sprite atlas and regular sprite-sheet coordinate helpers.

use std::collections::HashMap;

use super::frame::{Rect, UvRect};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpriteAtlas {
    texture_key: String,
    texture_size: [u32; 2],
    regions: HashMap<String, Rect>,
}

impl SpriteAtlas {
    pub fn new(texture_key: impl Into<String>, texture_size: [u32; 2]) -> Result<Self, String> {
        let texture_key = texture_key.into();
        if texture_key.trim().is_empty() {
            return Err("Sprite atlas texture key cannot be empty".to_owned());
        }
        if texture_size[0] == 0 || texture_size[1] == 0 {
            return Err("Sprite atlas dimensions must be non-zero".to_owned());
        }

        Ok(Self {
            texture_key,
            texture_size,
            regions: HashMap::new(),
        })
    }

    pub fn texture_key(&self) -> &str {
        &self.texture_key
    }

    pub fn texture_size(&self) -> [u32; 2] {
        self.texture_size
    }

    pub fn add_region(&mut self, name: impl Into<String>, region: Rect) -> Result<(), String> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err("Sprite atlas region name cannot be empty".to_owned());
        }
        if region.width == 0 || region.height == 0 {
            return Err(format!("Sprite atlas region '{name}' has zero area"));
        }
        let right = region
            .x
            .checked_add(region.width)
            .ok_or_else(|| format!("Sprite atlas region '{name}' overflows its x coordinate"))?;
        let bottom = region
            .y
            .checked_add(region.height)
            .ok_or_else(|| format!("Sprite atlas region '{name}' overflows its y coordinate"))?;
        if right > self.texture_size[0] || bottom > self.texture_size[1] {
            return Err(format!(
                "Sprite atlas region '{name}' is outside the texture bounds"
            ));
        }
        if self.regions.contains_key(&name) {
            return Err(format!("Sprite atlas region '{name}' already exists"));
        }

        self.regions.insert(name, region);
        Ok(())
    }

    pub fn region(&self, name: &str) -> Result<Rect, String> {
        self.regions
            .get(name)
            .copied()
            .ok_or_else(|| format!("Sprite atlas does not contain region '{name}'"))
    }

    pub fn uv(&self, name: &str) -> Result<UvRect, String> {
        let region = self.region(name)?;
        let width = self.texture_size[0] as f32;
        let height = self.texture_size[1] as f32;
        Ok(UvRect::new(
            [region.x as f32 / width, region.y as f32 / height],
            [
                (region.x + region.width) as f32 / width,
                (region.y + region.height) as f32 / height,
            ],
        ))
    }
}

/// Describes a uniformly-spaced sprite sheet whose dimensions divide evenly
/// into cells. Frame indices are row-major from the texture's top-left corner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpriteSheet {
    texture_key: String,
    texture_size: [u32; 2],
    frame_size: [u32; 2],
    columns: u32,
    rows: u32,
}

impl SpriteSheet {
    pub fn new(
        texture_key: impl Into<String>,
        texture_size: [u32; 2],
        frame_size: [u32; 2],
    ) -> Result<Self, String> {
        let texture_key = texture_key.into();
        if texture_key.trim().is_empty() {
            return Err("Sprite sheet texture key cannot be empty".to_owned());
        }
        if texture_size.contains(&0) || frame_size.contains(&0) {
            return Err("Sprite sheet and frame dimensions must be non-zero".to_owned());
        }
        if texture_size[0] % frame_size[0] != 0 || texture_size[1] % frame_size[1] != 0 {
            return Err(
                "Sprite sheet dimensions must be exact multiples of its frame size".to_owned(),
            );
        }

        Ok(Self {
            texture_key,
            texture_size,
            frame_size,
            columns: texture_size[0] / frame_size[0],
            rows: texture_size[1] / frame_size[1],
        })
    }

    pub fn texture_key(&self) -> &str {
        &self.texture_key
    }

    pub fn frame_count(&self) -> u32 {
        self.columns * self.rows
    }

    pub fn uv_for_frame(&self, frame_index: u32) -> Result<UvRect, String> {
        if frame_index >= self.frame_count() {
            return Err(format!(
                "Sprite sheet frame {frame_index} is outside 0..{}",
                self.frame_count()
            ));
        }

        let column = frame_index % self.columns;
        let row = frame_index / self.columns;
        let pixel_x = column * self.frame_size[0];
        let pixel_y = row * self.frame_size[1];

        Ok(UvRect::new(
            [
                pixel_x as f32 / self.texture_size[0] as f32,
                pixel_y as f32 / self.texture_size[1] as f32,
            ],
            [
                (pixel_x + self.frame_size[0]) as f32 / self.texture_size[0] as f32,
                (pixel_y + self.frame_size[1]) as f32 / self.texture_size[1] as f32,
            ],
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_regions_convert_pixel_bounds_to_normalized_uvs() {
        let mut atlas = SpriteAtlas::new("characters", [256, 128]).unwrap();
        atlas
            .add_region("hero_idle", Rect::new(64, 32, 32, 48))
            .unwrap();
        assert_eq!(
            atlas.uv("hero_idle").unwrap(),
            UvRect::new([0.25, 0.25], [0.375, 0.625])
        );
    }

    #[test]
    fn atlas_rejects_regions_outside_texture_and_duplicate_names() {
        let mut atlas = SpriteAtlas::new("ui", [64, 64]).unwrap();
        assert!(atlas.add_region("bad", Rect::new(60, 0, 8, 8)).is_err());
        atlas.add_region("button", Rect::new(0, 0, 16, 16)).unwrap();
        assert!(atlas
            .add_region("button", Rect::new(16, 0, 16, 16))
            .is_err());
    }

    #[test]
    fn sprite_sheet_uses_row_major_frame_indices() {
        let sheet = SpriteSheet::new("walk", [128, 64], [32, 32]).unwrap();
        assert_eq!(sheet.frame_count(), 8);
        assert_eq!(
            sheet.uv_for_frame(5).unwrap(),
            UvRect::new([0.25, 0.5], [0.5, 1.0])
        );
    }

    #[test]
    fn sprite_sheet_rejects_invalid_dimensions_and_frame_indices() {
        assert!(SpriteSheet::new("bad", [100, 32], [24, 32]).is_err());
        let sheet = SpriteSheet::new("walk", [64, 32], [32, 32]).unwrap();
        assert!(sheet.uv_for_frame(2).is_err());
    }
}
