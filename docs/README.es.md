# product-trim

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![crates.io downloads](https://img.shields.io/crates/d/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![docs.rs](https://img.shields.io/docsrs/product-trim?style=social&logo=docsdotrs)](https://docs.rs/product-trim)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/product-trim/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/product-trim/actions/workflows/ci.yml)

Recorta el fondo liso alrededor de la foto de un producto y la vuelve a
encuadrar, centrada, en un lienzo cuadrado o de cualquier otra forma.

Las fotos de catálogo llegan con espacios en blanco desiguales: un producto llena
el cuadro y el siguiente es un objeto pequeño en una esquina. `product-trim` les
da a todas el mismo encuadre, para que una cuadrícula de productos quede
alineada.

## Uso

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

O pruébala con un archivo tuyo:

```sh
cargo run --example square -- photo.jpg square.png
```

## Qué hace

- **Detecta el fondo**, un color liso o transparencia, a partir del borde de la
  foto.
- **Ignora el ruido** como los artefactos de JPEG y el polvo.
- **Conserva las sombras suaves.** Los pixeles originales se reutilizan dentro del
  margen, y solo se rellena lo que queda fuera de la foto.
- **Nunca cambia la escala.** Redimensiona después con el filtro que prefieras.
- **Nunca adivina.** Si no hay un fondo liso, devuelve un error, y puedes
  conservar la original.

No quita fondos complejos. Para eso se necesita un modelo de segmentación.

## Ajustes

| Método | Predeterminado | Significado |
|---|---|---|
| `tolerance` | 16 | Mayor diferencia por canal que todavía cuenta como fondo |
| `noise` | 0.003 | Proporción de una línea que debe ser contenido para que se conserve |
| `margin` | 0 | Espacio de cada lado, como proporción del lado final más largo |
| `aspect` | `Content` | Forma del lienzo |

## Opciones

| Opción | Predeterminada | Agrega |
|---|---|---|
| `image-025` | sí | `Trimmer::trim_image` para `DynamicImage` de `image` 0.25 |

Sin ella, la biblioteca no tiene dependencias y trabaja con búferes RGBA sin
procesar. La versión forma parte del nombre de la opción para poder soportar una
nueva versión de `image` sin romper la API 1.x de esta biblioteca.

## Versión mínima de Rust

Rust 1.88.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero
lee [CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/product-trim/discussions) para las preguntas.

## Licencia

[product-trim](https://github.com/fernandodilland/product-trim) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
