//! Turns a product photo into a centred square.
//!
//! ```sh
//! cargo run --example square -- photo.jpg square.png
//! ```
use product_trim::{Aspect, Trimmer};
use std::{env, error::Error};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let (Some(input), Some(output)) = (args.next(), args.next()) else {
        return Err("usage: square <input> <output>".into());
    };
    let photo = image::open(input)?;
    let square = Trimmer::new()
        .aspect(Aspect::SQUARE)
        .margin(0.08)
        .trim_image(&photo)?;
    square.save(&output)?;
    println!(
        "{}x{} -> {}x{}",
        photo.width(),
        photo.height(),
        square.width(),
        square.height()
    );
    Ok(())
}
