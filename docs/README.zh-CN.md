# product-trim

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![crates.io downloads](https://img.shields.io/crates/d/product-trim?style=social&logo=rust)](https://crates.io/crates/product-trim)
[![docs.rs](https://img.shields.io/docsrs/product-trim?style=social&logo=docsdotrs)](https://docs.rs/product-trim)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/product-trim/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/product-trim/actions/workflows/ci.yml)

裁掉商品照片周围的纯色背景，并将商品居中重新构图到正方形或任意其他画布上。

商品目录照片的留白往往参差不齐：一件商品占满整个画面，下一件却是缩在角落里的小物体。`product-trim` 让它们都采用相同的构图，使商品网格整齐对齐。

## 用法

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

也可以用你自己的文件试一试：

```sh
cargo run --example square -- photo.jpg square.png
```

## 它做什么

- **检测背景**：根据照片边缘判断背景是纯色还是透明。
- **忽略噪点**，例如 JPEG 压缩伪影和灰尘。
- **保留柔和阴影**。边距范围内复用原始像素，只填充超出照片范围的部分。
- **从不缩放**。之后请用你喜欢的滤波器调整尺寸。
- **从不猜测**。如果没有纯色背景，它会返回错误，你可以保留原图。

它不能去除复杂背景。那需要分割模型。

## 设置

| 方法 | 默认值 | 含义 |
|---|---|---|
| `tolerance` | 16 | 仍被视为背景的每通道最大差值 |
| `noise` | 0.003 | 一行或一列中内容需占到多大比例，该行或列才会被保留 |
| `margin` | 0 | 每一侧的留白，按成品最长边的比例计算 |
| `aspect` | `Content` | 画布的形状 |

## Features

| Feature | 默认启用 | 添加的内容 |
|---|---|---|
| `image-025` | 是 | 面向 `image` 0.25 中 `DynamicImage` 的 `Trimmer::trim_image` |

不启用它时，本 crate 没有任何依赖，直接处理原始 RGBA 缓冲区。版本号是 feature 名称的一部分，这样在支持新的 `image` 版本时，不会破坏本 crate 的 1.x API。

## 最低支持的 Rust 版本

Rust 1.88。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/product-trim/discussions) 提问。

## 许可证

[product-trim](https://github.com/fernandodilland/product-trim) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
