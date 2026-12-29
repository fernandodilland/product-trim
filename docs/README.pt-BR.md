# product-trim

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![crates.io downloads](https://img.shields.io/crates/d/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![docs.rs](https://img.shields.io/docsrs/product-trim?style=social&logo=docsdotrs)](https://docs.rs/product-trim)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/product-trim/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/product-trim/actions/workflows/ci.yml)

Recorte o fundo liso ao redor de uma foto de produto e reenquadre-a,
centralizada, em uma tela quadrada ou de qualquer outro formato.

Fotos de catálogo chegam com espaços em branco desiguais: um produto preenche o
quadro e o seguinte é um objeto pequeno em um canto. O `product-trim` dá a todas
o mesmo enquadramento, para que uma grade de produtos fique alinhada.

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

Ou experimente em um arquivo seu:

```sh
cargo run --example square -- photo.jpg square.png
```

## O que ele faz

- **Detecta o fundo**, uma cor lisa ou transparência, a partir da borda da foto.
- **Ignora ruídos**, como artefatos de JPEG e poeira.
- **Mantém sombras suaves.** Os pixels originais são reaproveitados dentro da
  margem, e somente o que fica fora da foto é preenchido.
- **Nunca muda a escala.** Redimensione depois com o filtro que preferir.
- **Nunca tenta adivinhar.** Sem um fundo liso, ele retorna um erro, e você pode
  ficar com o original.

Ele não remove fundos complexos. Isso exige um modelo de segmentação.

## Configurações

| Método | Padrão | Significado |
|---|---|---|
| `tolerance` | 16 | Maior diferença por canal que ainda conta como fundo |
| `noise` | 0.003 | Proporção de uma linha que precisa ser conteúdo para a linha ser mantida |
| `margin` | 0 | Espaço em cada lado, como proporção do maior lado do resultado |
| `aspect` | `Content` | Formato da tela |

## Features

| Feature | Padrão | O que adiciona |
|---|---|---|
| `image-025` | sim | `Trimmer::trim_image` para `DynamicImage` do `image` 0.25 |

Sem ela, o crate não tem dependências e trabalha com buffers RGBA brutos. A
versão faz parte do nome da feature para que uma nova versão do `image` possa
ser suportada sem quebrar a API 1.x deste crate.

## Versão mínima de Rust suportada

Rust 1.88.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/product-trim/discussions) para
perguntas.

## Licença

O [product-trim](https://github.com/fernandodilland/product-trim) é distribuído
sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
