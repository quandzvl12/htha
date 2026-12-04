//! Decoded CPU texture data. GPU-specific texture objects live in the WGPU backend.

use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextureData {
    pub width: u32,
    pub height: u32,
    pub rgba8: Vec<u8>,
}

impl TextureData {
    pub fn from_rgba8(width: u32, height: u32, rgba8: Vec<u8>) -> Result<Self, String> {
        if width == 0 || height == 0 {
            return Err("Texture dimensions must be non-zero".to_owned());
        }
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|pixels| pixels.checked_mul(4))
            .ok_or_else(|| "Texture byte size overflows addressable memory".to_owned())?;
        if rgba8.len() != expected {
            return Err(format!(
                "Texture has {} bytes but {expected} RGBA8 bytes are required",
                rgba8.len()
            ));
        }

        Ok(Self {
            width,
            height,
            rgba8,
        })
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let decoded = image::open(path)
            .map_err(|error| format!("Failed to decode texture '{}': {error}", path.display()))?
            .to_rgba8();
        Self::from_rgba8(decoded.width(), decoded.height(), decoded.into_raw())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgba8_texture_validates_dimensions_and_byte_count() {
        let texture = TextureData::from_rgba8(2, 1, vec![255; 8]).unwrap();
        assert_eq!(texture.width, 2);
        assert_eq!(texture.height, 1);
        assert_eq!(texture.rgba8.len(), 8);
        assert!(TextureData::from_rgba8(0, 1, Vec::new()).is_err());
        assert!(TextureData::from_rgba8(1, 1, vec![0; 3]).is_err());
    }
}
