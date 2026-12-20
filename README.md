etag-rs
====================

[![Rust](https://github.com/DoumanAsh/etag-rs/actions/workflows/rust.yml/badge.svg)](https://github.com/DoumanAsh/etag-rs/actions/workflows/rust.yml)
[![Crates.io](https://img.shields.io/crates/v/etag.svg)](https://crates.io/crates/etag)
[![Docs.rs](https://docs.rs/etag/badge.svg)](https://docs.rs/etag)

Simple EntityTag implementation.

# Features

- `std` - Add `EntityTag::from_file_meta` in order to generate ETag using file's metadata.
- `http` - Add `From<EntityTag> for http::HeaderValue` to provide safe and efficient conversion to header value.

# Usage

```rust
use etag::EntityTag;

fn main() {
    let my_tag = EntityTag::strong("lolka");
    let text_etag = my_tag.to_string();
    let parse_tag = text_etag.parse::<EntityTag>().unwrap();

    assert!(my_tag.strong_eq(&parse_tag));
}
```
