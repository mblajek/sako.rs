# Środowisko deweloperskie sako.rs: Rust, formatowanie, lint, cel WebAssembly.
FROM rust:1-trixie

RUN rustup component add rustfmt clippy \
 && rustup target add wasm32-unknown-unknown

WORKDIR /work
