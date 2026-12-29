//! Trim the plain background around a product photo and re-frame it.
//!
//! Catalogue photos arrive with uneven white space: one product fills the frame
//! and the next one is a small object in a corner. This crate finds the plain
//! background, cuts it away and places the product in the centre of a new
//! canvas with an even margin, so that a grid of products lines up.
//!
//! ```
//! # #[cfg(feature = "image-025")] {
//! use image::{DynamicImage, Rgb, RgbImage};
//! use product_trim::{Aspect, Trimmer};
//!
//! // A 40x20 red product, off-centre on a white 200x100 photo.
//! let photo = RgbImage::from_fn(200, 100, |x, y| {
//!     let product = (10..50).contains(&x) && (5..25).contains(&y);
//!     if product { Rgb([200, 30, 30]) } else { Rgb([255, 255, 255]) }
//! });
//!
//! let square = Trimmer::new()
//!     .aspect(Aspect::SQUARE)
//!     .margin(0.1)
//!     .trim_image(&DynamicImage::from(photo))
//!     .expect("the background is plain white");
//!
//! assert_eq!((square.width(), square.height()), (50, 50));
//! # }
//! ```
//!
//! # How it works
//!
//! 1. **Background.** The dominant colour of the outer edge of the photo is
//!    taken as background. If the edge is mostly transparent, transparency is.
//! 2. **Content.** Every pixel that differs from the background by more than
//!    the [tolerance](Trimmer::tolerance) is content. Rows and columns with only
//!    a few such pixels count as noise, so JPEG artefacts and dust do not stop
//!    the trimming.
//! 3. **Framing.** The content is centred on a canvas with the requested
//!    [margin](Trimmer::margin) and [aspect ratio](Trimmer::aspect). Original
//!    pixels are reused where they exist, which keeps soft shadows, and the rest
//!    is filled with the background colour. Nothing is ever rescaled.
//!
//! When the edge has no dominant colour there is no plain background to trim and
//! [`Trimmer`] returns [`TrimError::NoPlainBackground`] instead of guessing.
//! This is not a tool for removing complex backgrounds.
//!
//! # Features
//!
//! - `image-025` (default): methods for `DynamicImage` from `image` 0.25.
//!
//! Without it the crate has no dependencies and works on raw RGBA buffers
//! through [`Rgba`].
#![cfg_attr(docsrs, feature(doc_cfg))]

mod detect;
mod frame;
#[cfg(feature = "image-025")]
mod image_025;
mod pixels;

pub use detect::{Background, Detection};
pub use frame::{Aspect, Frame};
pub use pixels::{Rect, Rgba, RgbaBuffer};

use std::fmt;

/// Settings for trimming. Create one and reuse it for every photo.
///
/// ```
/// use product_trim::{Aspect, Trimmer};
///
/// let trimmer = Trimmer::new().aspect(Aspect::ratio(4, 5)).margin(0.05).tolerance(24);
/// # let _ = trimmer;
/// ```
#[derive(Debug, Clone, PartialEq)]
#[must_use = "a trimmer does nothing until it is given an image"]
pub struct Trimmer {
    pub(crate) tolerance: u8,
    pub(crate) noise: f32,
    pub(crate) margin: f32,
    pub(crate) aspect: Aspect,
}

impl Default for Trimmer {
    fn default() -> Self {
        Self {
            tolerance: 16,
            noise: 0.003,
            margin: 0.0,
            aspect: Aspect::Content,
        }
    }
}

impl Trimmer {
    /// Trims tightly around the content, with the default tolerance of 16.
    pub fn new() -> Self {
        Self::default()
    }

    /// How far a colour channel may be from the background and still count as
    /// background, from 0 to 255. Raise it for uneven lighting or strong JPEG
    /// compression; lower it for pale products.
    pub fn tolerance(mut self, tolerance: u8) -> Self {
        self.tolerance = tolerance;
        self
    }

    /// The share of a row or column that must be content for it to be kept,
    /// clamped to between 0 and 0.5. The default is 0.003, or 3 pixels in 1000.
    pub fn noise(mut self, share: f32) -> Self {
        self.noise = if share.is_nan() {
            0.0
        } else {
            share.clamp(0.0, 0.5)
        };
        self
    }

    /// Empty space on each side, as a share of the longest side of the finished
    /// canvas, clamped to between 0 and 0.45.
    ///
    /// With a margin of 0.1, a square canvas is 80% product along its longest
    /// side.
    pub fn margin(mut self, share: f32) -> Self {
        self.margin = if share.is_nan() {
            0.0
        } else {
            share.clamp(0.0, 0.45)
        };
        self
    }

    /// The shape of the finished canvas. By default it follows the content.
    pub fn aspect(mut self, aspect: Aspect) -> Self {
        self.aspect = aspect;
        self
    }

    /// Finds the background and the content without producing an image.
    ///
    /// # Errors
    ///
    /// See [`TrimError`].
    pub fn detect(&self, image: Rgba<'_>) -> Result<Detection, TrimError> {
        detect::detect(self, image)
    }

    /// Trims and re-frames a raw RGBA image.
    ///
    /// # Errors
    ///
    /// See [`TrimError`].
    pub fn trim(&self, image: Rgba<'_>) -> Result<RgbaBuffer, TrimError> {
        let detection = self.detect(image)?;
        Ok(self.frame(&detection).render(image, detection.background))
    }

    /// Works out the canvas for a detection. Useful for applying the same crop
    /// to another copy of the photo.
    #[must_use]
    pub fn frame(&self, detection: &Detection) -> Frame {
        Frame::new(detection.content, self.margin, self.aspect)
    }
}

/// Why a photo could not be trimmed.
///
/// Neither case is a defect in the photo. A sensible reaction to both is to keep
/// the original.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum TrimError {
    /// The edge of the photo has no dominant colour.
    NoPlainBackground,
    /// The whole photo is background.
    NoContent,
}

impl fmt::Display for TrimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoPlainBackground => "the edge of the image has no dominant colour",
            Self::NoContent => "the image contains nothing but background",
        })
    }
}

impl std::error::Error for TrimError {}

#[cfg(all(doctest, feature = "image-025"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
