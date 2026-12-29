//! Trimming on raw buffers, which works without any feature.
use product_trim::{Aspect, Background, Rect, Rgba, TrimError, Trimmer};
use proptest::prelude::*;

const RED: [u8; 4] = [200, 30, 30, 255];
const WHITE: [u8; 4] = [255; 4];

/// Draws `rect` in red over `background`.
fn photo(width: u32, height: u32, rect: Rect, background: [u8; 4]) -> Vec<u8> {
    let inside = |v: u32, from: u32, len: u32| (from..from + len).contains(&v);
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .flat_map(|(x, y)| {
            let product = inside(x, rect.x, rect.width) && inside(y, rect.y, rect.height);
            if product { RED } else { background }
        })
        .collect()
}

fn rect(x: u32, y: u32, width: u32, height: u32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn finds_the_background_and_the_content() {
    let data = photo(100, 80, rect(10, 20, 30, 40), WHITE);
    let found = Trimmer::new()
        .detect(Rgba::new(&data, 100, 80).unwrap())
        .unwrap();
    assert_eq!(found.background, Background::Color([255; 3]));
    assert_eq!(found.content, rect(10, 20, 30, 40));
    assert!((found.confidence - 1.0).abs() < f32::EPSILON);
}

#[test]
fn a_transparent_edge_is_a_background() {
    let data = photo(50, 50, rect(5, 6, 7, 8), [0; 4]);
    let image = Rgba::new(&data, 50, 50).unwrap();
    let found = Trimmer::new().detect(image).unwrap();
    assert_eq!(found.background, Background::Transparent);
    assert_eq!(found.content, rect(5, 6, 7, 8));
    let square = Trimmer::new()
        .aspect(Aspect::SQUARE)
        .margin(0.25)
        .trim(image)
        .unwrap();
    assert_eq!((square.width(), square.height()), (16, 16));
    assert_eq!(&square.as_bytes()[..4], &[0; 4]);
}

#[test]
fn noise_does_not_stop_the_trimming() {
    let mut data = photo(1000, 1000, rect(400, 400, 200, 200), WHITE);
    for (x, y) in [(3, 3), (990, 5), (7, 985), (500, 20)] {
        data[(y * 1000 + x) * 4] = 0;
    }
    let image = Rgba::new(&data, 1000, 1000).unwrap();
    assert_eq!(
        Trimmer::new().detect(image).unwrap().content,
        rect(400, 400, 200, 200)
    );
    // With noise handling off, the specks are content.
    let strict = Trimmer::new().noise(0.0).detect(image).unwrap();
    assert_eq!(strict.content, rect(3, 3, 988, 983));
}

#[test]
fn uneven_lighting_is_still_one_background() {
    // A grey gradient that crosses the boundary between two colour groups.
    let data: Vec<u8> = (0..100_u32)
        .flat_map(|y| (0..100_u32).map(move |x| (x, y)))
        .flat_map(|(x, y)| {
            let light = 218 + (x / 10) as u8;
            let product = (30..60).contains(&x) && (30..70).contains(&y);
            if product {
                RED
            } else {
                [light, light, light, 255]
            }
        })
        .collect();
    let found = Trimmer::new()
        .detect(Rgba::new(&data, 100, 100).unwrap())
        .unwrap();
    assert_eq!(found.content, rect(30, 30, 30, 40));
}

#[test]
fn refuses_to_guess() {
    let blank = photo(20, 20, rect(0, 0, 0, 0), WHITE);
    let blank = Trimmer::new().trim(Rgba::new(&blank, 20, 20).unwrap());
    assert_eq!(blank.unwrap_err(), TrimError::NoContent);

    let busy: Vec<u8> = (0..400_u32)
        .flat_map(|i| {
            let v = (i.wrapping_mul(2_654_435_761) >> 13) as u8;
            [v, v.wrapping_mul(31), v.wrapping_mul(77), 255]
        })
        .collect();
    let busy = Trimmer::new().trim(Rgba::new(&busy, 20, 20).unwrap());
    assert_eq!(busy.unwrap_err(), TrimError::NoPlainBackground);
}

#[test]
fn margins_are_a_share_of_the_longest_side() {
    let data = photo(300, 300, rect(100, 100, 80, 40), WHITE);
    let image = Rgba::new(&data, 300, 300).unwrap();
    let size = |t: Trimmer| {
        let out = t.margin(0.1).trim(image).unwrap();
        (out.width(), out.height())
    };
    assert_eq!(size(Trimmer::new()), (100, 60));
    assert_eq!(size(Trimmer::new().aspect(Aspect::SQUARE)), (100, 100));
    assert_eq!(size(Trimmer::new().aspect(Aspect::ratio(2, 1))), (133, 67));
}

#[test]
fn the_canvas_can_reach_outside_the_photo() {
    // The product touches the top-left corner.
    let data = photo(40, 40, rect(0, 0, 10, 10), WHITE);
    let out = Trimmer::new()
        .margin(0.25)
        .trim(Rgba::new(&data, 40, 40).unwrap())
        .unwrap();
    assert_eq!((out.width(), out.height()), (20, 20));
    let pixel = |x: usize, y: usize| &out.as_bytes()[(y * 20 + x) * 4..][..4];
    assert_eq!(pixel(4, 4), WHITE);
    assert_eq!(pixel(5, 5), RED);
    assert_eq!(pixel(14, 14), RED);
    assert_eq!(pixel(15, 15), WHITE);
}

#[test]
fn odd_settings_are_clamped() {
    assert_eq!(Trimmer::new().margin(f32::NAN), Trimmer::new());
    assert_eq!(Trimmer::new().margin(9.0), Trimmer::new().margin(0.45));
    let data = photo(9, 9, rect(4, 4, 1, 1), WHITE);
    let image = Rgba::new(&data, 9, 9).unwrap();
    assert!(
        Trimmer::new()
            .aspect(Aspect::ratio(0, 0))
            .trim(image)
            .is_ok()
    );
    assert!(
        Trimmer::new()
            .aspect(Aspect::ratio(9, 1))
            .margin(0.45)
            .trim(image)
            .is_ok()
    );
}

proptest! {
    #[test]
    fn any_product_is_kept_whole_and_centred(
        (w, h, x, y) in (2_u32..40, 2_u32..40, 1_u32..50, 1_u32..50),
        margin in 0.0_f32..0.45,
        (rw, rh) in (1_u32..5, 1_u32..5),
    ) {
        let (width, height) = (x + w + 1, y + h + 1);
        let data = photo(width, height, rect(x, y, w, h), WHITE);
        let image = Rgba::new(&data, width, height).unwrap();
        let trimmer = Trimmer::new().noise(0.0).margin(margin).aspect(Aspect::ratio(rw, rh));
        let out = trimmer.trim(image).unwrap();

        let red = out.as_bytes().as_chunks::<4>().0.iter().filter(|p| **p == RED).count();
        prop_assert_eq!(red as u32, w * h);

        let view = Rgba::new(out.as_bytes(), out.width(), out.height()).unwrap();
        if let Ok(again) = trimmer.detect(view) && again.background == Background::Color([255; 3]) {
            let content = again.content;
            let right = out.width() - content.x - content.width;
            let bottom = out.height() - content.y - content.height;
            prop_assert!(content.x.abs_diff(right) <= 1);
            prop_assert!(content.y.abs_diff(bottom) <= 1);
        }
    }
}
