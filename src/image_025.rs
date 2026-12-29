use crate::{Rgba, TrimError, Trimmer};
use image::{DynamicImage, RgbaImage};

#[cfg_attr(docsrs, doc(cfg(feature = "image-025")))]
impl Trimmer {
    /// Trims and re-frames an image from the `image` crate.
    ///
    /// The result is 8-bit RGB, or RGBA if the original has transparency.
    /// Rotate the photo according to its EXIF orientation first: `image` does
    /// not do it on its own.
    ///
    /// # Errors
    ///
    /// See [`TrimError`]. An image without pixels has no content.
    pub fn trim_image(&self, image: &DynamicImage) -> Result<DynamicImage, TrimError> {
        let rgba = image.to_rgba8();
        let (width, height) = rgba.dimensions();
        let view = Rgba::new(rgba.as_raw(), width, height).ok_or(TrimError::NoContent)?;
        let trimmed = self.trim(view)?;
        let (width, height) = (trimmed.width(), trimmed.height());
        let trimmed = RgbaImage::from_raw(width, height, trimmed.into_bytes())
            .map(DynamicImage::ImageRgba8)
            .ok_or(TrimError::NoContent)?;
        Ok(if image.color().has_alpha() {
            trimmed
        } else {
            trimmed.to_rgb8().into()
        })
    }
}
