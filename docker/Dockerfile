FROM rust:1.98.1-slim-bookworm

# libclang-dev: bindgen (ch06_ffi) parses C headers through libclang.
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    libclang-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace
