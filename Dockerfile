# Builds podzilla-rs. Same as the Go Dockerfile, but with Rust instead of Go.
FROM rust:1
WORKDIR /app
COPY . .
RUN cargo build --release
# whisper, ffmpeg and the models: TODO (the Go image had them, can we copy them from there?)
CMD ["./target/release/podzilla-rs"]
