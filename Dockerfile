# Środowisko sako.rs: Rust, formatowanie, lint, cel WebAssembly, serwer stron (python3).
FROM rust:1-trixie

RUN rustup component add rustfmt clippy \
 && rustup target add wasm32-unknown-unknown \
 && apt-get update && apt-get install -y --no-install-recommends bash python3 \
 && rm -rf /var/lib/apt/lists/*

COPY docker/start.sh /usr/local/bin/sako-start
COPY docker/rebuild.sh /usr/local/bin/przebuduj
RUN chmod +x /usr/local/bin/sako-start /usr/local/bin/przebuduj

WORKDIR /work
EXPOSE 8041
CMD ["sako-start"]
