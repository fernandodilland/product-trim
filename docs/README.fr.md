# product-trim

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![crates.io downloads](https://img.shields.io/crates/d/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![docs.rs](https://img.shields.io/docsrs/product-trim?style=social&logo=docsdotrs)](https://docs.rs/product-trim)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/product-trim/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/product-trim/actions/workflows/ci.yml)

Rognez le fond uni autour d'une photo de produit et recadrez-la, centrée, sur un
canevas carré ou de toute autre forme.

Les photos de catalogue arrivent avec des espaces blancs irréguliers : un produit
remplit le cadre et le suivant n'est qu'un petit objet dans un coin.
`product-trim` leur donne à toutes le même cadrage, afin qu'une grille de
produits soit alignée.

## Utilisation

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

Ou essayez-le sur un fichier à vous :

```sh
cargo run --example square -- photo.jpg square.png
```

## Ce qu'il fait

- **Détecte le fond**, une couleur unie ou la transparence, à partir du bord de
  la photo.
- **Ignore le bruit** tel que les artefacts JPEG et la poussière.
- **Conserve les ombres douces.** Les pixels d'origine sont réutilisés à
  l'intérieur de la marge, et seul ce qui se trouve en dehors de la photo est
  rempli.
- **Ne redimensionne jamais.** Redimensionnez ensuite avec le filtre de votre
  choix.
- **Ne devine jamais.** En l'absence de fond uni, il renvoie une erreur, et vous
  pouvez conserver l'original.

Il ne supprime pas les fonds complexes. Cela requiert un modèle de segmentation.

## Réglages

| Méthode | Par défaut | Signification |
|---|---|---|
| `tolerance` | 16 | Plus grand écart par canal encore considéré comme du fond |
| `noise` | 0.003 | Part d'une ligne qui doit être du contenu pour que la ligne soit conservée |
| `margin` | 0 | Espace de chaque côté, en proportion du plus long côté final |
| `aspect` | `Content` | Forme du canevas |

## Fonctionnalités

| Fonctionnalité | Par défaut | Ajoute |
|---|---|---|
| `image-025` | oui | `Trimmer::trim_image` pour le `DynamicImage` d'`image` 0.25 |

Sans elle, la crate n'a aucune dépendance et travaille sur des tampons RGBA
bruts. La version fait partie du nom de la fonctionnalité afin qu'une nouvelle
version d'`image` puisse être prise en charge sans casser l'API 1.x de cette
crate.

## Version minimale de Rust prise en charge

Rust 1.88.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/product-trim/discussions) pour
vos questions.

## Licence

[product-trim](https://github.com/fernandodilland/product-trim) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
