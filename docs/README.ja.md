# product-trim

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![crates.io downloads](https://img.shields.io/crates/d/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![docs.rs](https://img.shields.io/docsrs/product-trim?style=social&logo=docsdotrs)](https://docs.rs/product-trim)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/product-trim/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/product-trim/actions/workflows/ci.yml)

商品写真の周囲にある無地の背景を切り落とし、正方形などのキャンバスの中央に配置し直します。

カタログ用の写真は、余白が不ぞろいな状態で届きます。ある商品は画面いっぱいに写り、次の商品は隅に小さく写っているといった具合です。`product-trim` はすべての写真の構図をそろえるので、商品のグリッドが整然と並びます。

## 使い方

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

手元のファイルで試すこともできます。

```sh
cargo run --example square -- photo.jpg square.png
```

## 処理内容

- **背景を検出します。** 写真の縁から、無地の色または透明の背景を判定します。
- **ノイズを無視します。** JPEG のアーティファクトやほこりなどが対象です。
- **柔らかい影を残します。** 余白の内側では元のピクセルを再利用し、写真の外側にはみ出す部分だけを塗りつぶします。
- **拡大縮小は行いません。** 必要に応じて、後から好みのフィルターでリサイズしてください。
- **推測はしません。** 無地の背景がない場合はエラーを返すので、元の写真をそのまま使えます。

複雑な背景は除去できません。それにはセグメンテーションモデルが必要です。

## 設定

| メソッド | デフォルト | 意味 |
|---|---|---|
| `tolerance` | 16 | 背景とみなすチャンネルごとの最大の差 |
| `noise` | 0.003 | ライン (行または列) を残すために必要な、内容が占める割合 |
| `margin` | 0 | 各辺の余白。仕上がりの長辺に対する割合 |
| `aspect` | `Content` | キャンバスの形 |

## フィーチャー

| フィーチャー | デフォルト | 追加されるもの |
|---|---|---|
| `image-025` | 有効 | `image` 0.25 の `DynamicImage` 向けの `Trimmer::trim_image` |

これを無効にすると、このクレートに依存クレートはなくなり、生の RGBA バッファーを対象に動作します。フィーチャー名にバージョンが含まれているのは、このクレートの 1.x API を壊さずに `image` の新しいリリースに対応できるようにするためです。

## サポートする最小の Rust バージョン

Rust 1.88 です。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/product-trim/discussions) をご利用ください。

## ライセンス

[product-trim](https://github.com/fernandodilland/product-trim) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
