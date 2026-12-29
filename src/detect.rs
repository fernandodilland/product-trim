use crate::{Rect, Rgba, TrimError, Trimmer};

/// The smallest share of the edge that must look alike to call it a background.
const MIN_EDGE_SHARE: f32 = 0.6;
/// Pixels with less opacity than this are treated as transparent.
const MIN_ALPHA: u8 = 16;

/// What surrounds the product.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Background {
    /// A plain opaque colour, as red, green and blue.
    Color([u8; 3]),
    /// Transparency.
    Transparent,
}

impl Background {
    /// The pixel used to extend this background.
    pub(crate) fn fill(self) -> [u8; 4] {
        match self {
            Self::Color([r, g, b]) => [r, g, b, 255],
            Self::Transparent => [0; 4],
        }
    }

    fn matches(self, pixel: [u8; 4], tolerance: u8) -> bool {
        pixel[3] < MIN_ALPHA
            || match self {
                Self::Transparent => false,
                Self::Color(color) => pixel
                    .iter()
                    .zip(color)
                    .all(|(p, c)| p.abs_diff(c) <= tolerance),
            }
    }
}

/// The background of a photo and where its content is.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct Detection {
    /// What surrounds the content.
    pub background: Background,
    /// The smallest rectangle that holds the content.
    pub content: Rect,
    /// The share of the photo's edge that matches the background: at least 0.6
    /// and at most 1. Low values mean that the product touches the edge or that
    /// the background is not quite plain.
    pub confidence: f32,
}

pub(crate) fn detect(options: &Trimmer, image: Rgba<'_>) -> Result<Detection, TrimError> {
    let edge = edge_pixels(image);
    let background = dominant(&edge);
    let matching = edge
        .iter()
        .filter(|p| background.matches(**p, options.tolerance))
        .count();
    let confidence = matching as f32 / edge.len() as f32;
    if confidence < MIN_EDGE_SHARE {
        return Err(TrimError::NoPlainBackground);
    }

    let (width, height) = (image.width() as usize, image.height() as usize);
    let mut columns = vec![0_u32; width];
    let mut rows = vec![0_u32; height];
    for (y, row_count) in rows.iter_mut().enumerate() {
        for (column, pixel) in columns
            .iter_mut()
            .zip(image.row(y as u32).as_chunks::<4>().0)
        {
            let content = u32::from(!background.matches(*pixel, options.tolerance));
            *column += content;
            *row_count += content;
        }
    }

    let (x, w) = span(&columns, height, options.noise).ok_or(TrimError::NoContent)?;
    let (y, h) = span(&rows, width, options.noise).ok_or(TrimError::NoContent)?;
    let content = Rect {
        x,
        y,
        width: w,
        height: h,
    };
    Ok(Detection {
        background,
        content,
        confidence,
    })
}

/// The outermost pixels of the image, once each.
fn edge_pixels(image: Rgba<'_>) -> Vec<[u8; 4]> {
    let (w, h) = (image.width(), image.height());
    let horizontal = (0..w).flat_map(|x| [(x, 0), (x, h - 1)]);
    let vertical = (1..h.saturating_sub(1)).flat_map(|y| [(0, y), (w - 1, y)]);
    horizontal
        .chain(vertical)
        .map(|(x, y)| image.pixel(x, y))
        .collect()
}

/// The most common edge colour.
///
/// Colours are grouped by their top three bits. A background that straddles two
/// groups would be split, so every group also counts in a second grid that is
/// shifted by half a step, and the fullest group of both grids wins.
fn dominant(edge: &[[u8; 4]]) -> Background {
    let opaque: Vec<_> = edge.iter().filter(|p| p[3] >= MIN_ALPHA).collect();
    if opaque.len() * 2 < edge.len() {
        return Background::Transparent;
    }
    let mut best = (0_u32, [0_u32; 3]);
    for shift in [0_u16, 16] {
        let mut groups = vec![(0_u32, [0_u32; 3]); 9 * 9 * 9];
        for pixel in &opaque {
            let slot = |c: u8| usize::from((u16::from(c) + shift) >> 5);
            let index = slot(pixel[0]) * 81 + slot(pixel[1]) * 9 + slot(pixel[2]);
            let (count, sum) = &mut groups[index];
            *count += 1;
            sum.iter_mut()
                .zip(*pixel)
                .for_each(|(s, c)| *s += u32::from(*c));
        }
        best = groups
            .into_iter()
            .fold(best, |a, b| if b.0 > a.0 { b } else { a });
    }
    let (count, sum) = best;
    Background::Color(sum.map(|s| ((s + count / 2) / count.max(1)) as u8))
}

/// The first and last line with enough content, as an offset and a length.
fn span(counts: &[u32], line_length: usize, noise: f32) -> Option<(u32, u32)> {
    let needed = ((line_length as f32 * noise).ceil() as u32).max(1);
    let first = counts.iter().position(|c| *c >= needed)?;
    let last = counts.iter().rposition(|c| *c >= needed)?;
    Some((first as u32, (last - first + 1) as u32))
}
