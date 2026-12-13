#!/bin/bash
# запуск из корня репозитория: bash agents/Group052/build.sh
# собирает статичный Linux-движок agents/Group052/hexengine-rs
set -e
DIR=agents/Group052

RUSTFLAGS="-C target-cpu=x86-64-v3" cargo build --release --offline \
    --manifest-path "$DIR/rust/Cargo.toml" \
    --target x86_64-unknown-linux-musl \
    --target-dir /tmp/hexengine-rs-target
cp /tmp/hexengine-rs-target/x86_64-unknown-linux-musl/release/hexengine-rs "$DIR/hexengine-rs"
chmod +x "$DIR/hexengine-rs"
