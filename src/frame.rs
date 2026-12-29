use crate::{Background, Rect, Rgba, RgbaBuffer};

/// The shape of the finished canvas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Aspect {
    /// As wide and as tall as the content needs.
    Content,
    /// A fixed ratio of width to height. A zero is read as one.
    Ratio {
        /// Relative width.
        width: u32,
        /// Relative height.
        height: u32,
    },
}

impl Aspect {
    /// One to one.
    pub const SQUARE: Self = Self::Ratio {
        width: 1,
        height: 1,
    };

    /// A fixed ratio of width to height, such as `ratio(4, 5)`.
    #[must_use]
    pub const fn ratio(width: u32, height: u32) -> Self {
        Self::Ratio { width, height }
    }
}

/// A canvas and the position of the original photo relative to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Frame {
    /// Width of the canvas.
    pub width: u32,
    /// Height of the canvas.
    pub height: u32,
    /// Column of the original photo at the left edge of the canvas. Negative
    /// when the canvas starts outside the photo.
    pub x: i64,
    /// Row of the original photo at the top edge of the canvas. Negative when
    /// the canvas starts outside the photo.
    pub y: i64,
}

impl Frame {
    pub(crate) fn new(content: Rect, margin: f32, aspect: Aspect) -> Self {
        let (w, h) = (f64::from(content.width), f64::from(content.height));
        // The margin is a share of the longest finished side, L. The canvas has
        // to fit the content plus 2 * margin * L in both directions.
        let margin = f64::from(margin);
        let (width, height) = match aspect {
            Aspect::Content => {
                let border = margin * w.max(h) / (1.0 - 2.0 * margin);
                (w + 2.0 * border, h + 2.0 * border)
            }
            Aspect::Ratio { width, height } => {
                let (rw, rh) = (f64::from(width.max(1)), f64::from(height.max(1)));
                let longest = rw.max(rh);
                let (rw, rh) = (rw / longest, rh / longest);
                // A ratio so extreme that the margin leaves no room gives the
                // margin up instead of growing without limit.
                let room = |side: f64| {
                    if side > 2.0 * margin {
                        side - 2.0 * margin
                    } else {
                        side
                    }
                };
                let scale = (w / room(rw)).max(h / room(rh));
                (scale * rw, scale * rh)
            }
        };
        let side = |v: f64, min: u32| (v.round().min(f64::from(u32::MAX)) as u32).max(min);
        let (width, height) = (side(width, content.width), side(height, content.height));
        Self {
            width,
            height,
            x: i64::from(content.x) - i64::from((width - content.width) / 2),
            y: i64::from(content.y) - i64::from((height - content.height) / 2),
        }
    }

    /// Draws the canvas, filling whatever lies outside the photo.
    ///
    /// # Panics
    ///
    /// Panics if the canvas does not fit in memory, which takes an extreme
    /// aspect ratio.
    #[must_use]
    pub fn render(&self, image: Rgba<'_>, background: Background) -> RgbaBuffer {
        let (width, height) = (self.width as usize, self.height as usize);
        let mut data = background.fill().repeat(width * height);
        // The columns that canvas and photo share, in photo coordinates.
        let left = self.x.max(0);
        let right = (self.x + i64::from(self.width)).min(i64::from(image.width()));
        if left < right {
            let source = left as usize * 4..right as usize * 4;
            let at = (left - self.x) as usize * 4;
            for (y, line) in (self.y..).zip(data.chunks_exact_mut(width * 4)) {
                if let Some(y) = u32::try_from(y).ok().filter(|y| *y < image.height()) {
                    line[at..at + source.len()].copy_from_slice(&image.row(y)[source.clone()]);
                }
            }
        }
        RgbaBuffer {
            data,
            width: self.width,
            height: self.height,
        }
    }
}
