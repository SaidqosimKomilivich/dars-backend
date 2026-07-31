FROM rust:1.97.1-bookworm AS builder
WORKDIR /app

# Copy manifest first to cache dependencies
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() { println!(\"build stub\"); }" > src/main.rs
RUN cargo fetch

COPY . ./
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y libssl3 ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/darslik-backend ./
CMD ["./darslik-backend"]
