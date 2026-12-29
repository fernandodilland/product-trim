//! Trimming through the `image` crate, with real JPEG compression.
use image::{DynamicImage, ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
use product_trim::{Aspect, TrimError, Trimmer};
use std::io::Cursor;

#[test]
fn jpeg_artefacts_do_not_move_the_crop() {
    let clean = RgbImage::from_fn(640, 480, |x, y| {
        let (dx, dy) = (f64::from(x) - 200.0, f64::from(y) - 250.0);
        if dx.hypot(dy) < 90.0 {
            Rgb([20, 90, 160])
        } else {
            Rgb([250, 250, 250])
        }
    });
    let mut jpeg = Cursor::new(Vec::new());
    DynamicImage::from(clean)
        .write_to(&mut jpeg, ImageFormat::Jpeg)
        .unwrap();
    let photo = image::load_from_memory(jpeg.get_ref()).unwrap();

    let out = Trimmer::new()
        .aspect(Aspect::SQUARE)
        .trim_image(&photo)
        .unwrap();
    assert_eq!(out.width(), out.height());
    assert!((178..=186).contains(&out.width()), "{}", out.width());
    assert!(!out.color().has_alpha());
}

#[test]
fn transparency_is_preserved() {
    let mut logo = RgbaImage::new(60, 60);
    logo.put_pixel(30, 30, Rgba([1, 2, 3, 255]));
    let out = Trimmer::new().trim_image(&logo.into()).unwrap();
    assert!(out.color().has_alpha());
    assert_eq!((out.width(), out.height()), (1, 1));
}

#[test]
fn an_empty_image_has_no_content() {
    let empty = DynamicImage::new_rgb8(0, 0);
    assert_eq!(
        Trimmer::new().trim_image(&empty).unwrap_err(),
        TrimError::NoContent
    );
}
