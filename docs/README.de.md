# product-trim

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![crates.io downloads](https://img.shields.io/crates/d/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![docs.rs](https://img.shields.io/docsrs/product-trim?style=social&logo=docsdotrs)](https://docs.rs/product-trim)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/product-trim/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/product-trim/actions/workflows/ci.yml)

Schneide den einfarbigen Hintergrund um ein Produktfoto weg und setze es neu und
zentriert auf eine quadratische oder beliebige andere Leinwand.

Katalogfotos kommen mit ungleichmäßigem Weißraum an: Ein Produkt füllt das Bild,
und das nächste ist ein kleines Objekt in einer Ecke. `product-trim` gibt allen
denselben Bildausschnitt, sodass ein Produktraster sauber ausgerichtet ist.

## Verwendung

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

Oder probiere es mit einer eigenen Datei aus:

```sh
cargo run --example square -- photo.jpg square.png
```

## Was es macht

- **Erkennt den Hintergrund**, eine einheitliche Farbe oder Transparenz, am Rand
  des Fotos.
- **Ignoriert Rauschen** wie JPEG-Artefakte und Staub.
- **Behält weiche Schatten.** Innerhalb des Rands werden Originalpixel
  wiederverwendet, und nur was außerhalb des Fotos liegt, wird aufgefüllt.
- **Skaliert nie.** Ändere die Größe danach mit dem Filter deiner Wahl.
- **Rät nie.** Ohne einfarbigen Hintergrund gibt es einen Fehler zurück, und du
  kannst das Original behalten.

Komplexe Hintergründe entfernt es nicht. Dafür braucht es ein
Segmentierungsmodell.

## Einstellungen

| Methode | Standard | Bedeutung |
|---|---|---|
| `tolerance` | 16 | Größte Differenz pro Kanal, die noch als Hintergrund zählt |
| `noise` | 0.003 | Anteil einer Zeile, der Inhalt sein muss, damit sie erhalten bleibt |
| `margin` | 0 | Abstand auf jeder Seite, als Anteil der längsten fertigen Seite |
| `aspect` | `Content` | Form der Leinwand |

## Features

| Feature | Standard | Ergänzt |
|---|---|---|
| `image-025` | ja | `Trimmer::trim_image` für `DynamicImage` aus `image` 0.25 |

Ohne dieses Feature hat das Crate keine Abhängigkeiten und arbeitet mit rohen
RGBA-Puffern. Die Version ist Teil des Feature-Namens, damit ein neues
`image`-Release unterstützt werden kann, ohne die 1.x-API dieses Crates zu
brechen.

## Minimal unterstützte Rust-Version

Rust 1.88.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/product-trim/discussions) für
Fragen.

## Lizenz

[product-trim](https://github.com/fernandodilland/product-trim) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
