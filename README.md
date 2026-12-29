# product-trim

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![crates.io downloads](https://img.shields.io/crates/d/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![docs.rs](https://img.shields.io/docsrs/product-trim?style=social&logo=docsdotrs)](https://docs.rs/product-trim)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/product-trim/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/product-trim/actions/workflows/ci.yml)

Trim the plain background around a product photo and re-frame it, centred, on a
square or any other canvas.

Catalogue photos arrive with uneven white space: one product fills the frame and
the next is a small object in a corner. `product-trim` gives them all the same
framing, so that a grid of products lines up.

## Usage

```sh
cargo add product-trim
```

```rust,no_run
use product_trim::{Aspect, Trimmer};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let photo = image::open("photo.jpg")?;
    let square = Trimmer::new()
        .aspect(Aspect::SQUARE)
        .margin(0.08)
        .trim_image(&photo)?;
    square.save("square.png")?;
    Ok(())
}
```

Or try it on a file of your own:

```sh
cargo run --example square -- photo.jpg square.png
```

## What it does

- **Detects the background**, a plain colour or transparency, from the edge of
  the photo.
- **Ignores noise** such as JPEG artefacts and dust.
- **Keeps soft shadows.** Original pixels are reused inside the margin, and only
  what lies outside the photo is filled in.
- **Never rescales.** Resize afterwards with the filter you prefer.
- **Never guesses.** Without a plain background it returns an error, and you can
  keep the original.

It does not remove complex backgrounds. That takes a segmentation model.

## Settings

| Method | Default | Meaning |
|---|---|---|
| `tolerance` | 16 | Largest difference per channel that still counts as background |
| `noise` | 0.003 | Share of a line that must be content for the line to be kept |
| `margin` | 0 | Space on each side, as a share of the longest finished side |
| `aspect` | `Content` | Shape of the canvas |

## Features

| Feature | Default | Adds |
|---|---|---|
| `image-025` | yes | `Trimmer::trim_image` for `DynamicImage` from `image` 0.25 |

Without it the crate has no dependencies and works on raw RGBA buffers. The
version is part of the feature name so that a new `image` release can be
supported without breaking this crate's 1.x API.

## Minimum supported Rust version

Rust 1.88.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/product-trim/discussions) for questions.

## License

[product-trim](https://github.com/fernandodilland/product-trim) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
