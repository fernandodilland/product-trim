use std::fmt;

/// A borrowed 8-bit RGBA image: rows from top to bottom, no padding.
#[derive(Clone, Copy)]
pub struct Rgba<'a> {
    data: &'a [u8],
    width: u32,
    height: u32,
}

impl<'a> Rgba<'a> {
    /// Wraps a buffer. Returns `None` if a side is zero or if `data` is not
    /// exactly `width * height * 4` bytes long.
    ///
    /// ```
    /// use product_trim::Rgba;
    ///
    /// assert!(Rgba::new(&[0; 16], 2, 2).is_some());
    /// assert!(Rgba::new(&[0; 15], 2, 2).is_none());
    /// ```
    #[must_use]
    pub fn new(data: &'a [u8], width: u32, height: u32) -> Option<Self> {
        let expected = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        (expected > 0 && data.len() == expected).then_some(Self {
            data,
            width,
            height,
        })
    }

    /// Width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    pub(crate) fn row(&self, y: u32) -> &'a [u8] {
        let stride = self.width as usize * 4;
        &self.data[y as usize * stride..][..stride]
    }

    pub(crate) fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let at = x as usize * 4;
        self.row(y)[at..at + 4].try_into().unwrap_or_default()
    }
}

impl fmt::Debug for Rgba<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Rgba({}x{})", self.width, self.height)
    }
}

/// An owned 8-bit RGBA image, laid out like [`Rgba`].
#[derive(Clone, PartialEq, Eq)]
pub struct RgbaBuffer {
    pub(crate) data: Vec<u8>,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

impl RgbaBuffer {
    /// Width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.height
    }

    /// The bytes, four per pixel.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.data
    }

    /// Takes the bytes out of the buffer.
    #[must_use]
    pub fn into_bytes(self) -> Vec<u8> {
        self.data
    }
}

impl fmt::Debug for RgbaBuffer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RgbaBuffer({}x{})", self.width, self.height)
    }
}

/// A rectangle inside an image, in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(clippy::exhaustive_structs)]
pub struct Rect {
    /// Distance from the left edge.
    pub x: u32,
    /// Distance from the top edge.
    pub y: u32,
    /// Width.
    pub width: u32,
    /// Height.
    pub height: u32,
}
