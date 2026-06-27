# Use the official Rust image as the foundation
FROM rust:latest as builder

# Install mingw toolchain during image assembly
RUN apt-get update && apt-get install -y mingw-w64 && rm -rf /var/lib/apt/lists/*
# Pre-download the windows compiler target
RUN rustup target add x86_64-pc-windows-gnu

# Set the working directory inside the container
WORKDIR /app
COPY . .

RUN cargo build --release --target x86_64-pc-windows-gnu --locked