# keyfinder

High-level musical key detection for Rust.

## Library

```rust
use keyfinder::{detect_key_from_file, KeyNotation};

let key = detect_key_from_file("song.mp3", KeyNotation::Standard)?;
println!("Key: {}", key);
```

## CLI

```bash
$ keyfinder-cli song.mp3
Am
```

## License

GPL v3 or later.
