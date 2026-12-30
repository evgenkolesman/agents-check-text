FROM rust:1.101-slim-bookworm AS build
WORKDIR /src

# dependencies first, with an empty program: this layer is rebuilt only when they change
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && touch src/lib.rs && cargo build --release --locked && rm -rf src

COPY . .
# the empty files above are newer than ours would look to cargo
RUN touch src/main.rs src/lib.rs && cargo build --release --locked

# the result: the program and the C library it needs; no shell, no Rust, not root
FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /src/target/release/agents-check-text /agents-check-text

# inside a container "localhost" would be reachable only from the container itself
ENV APP_ADDRESS=0.0.0.0:8095 SCAN_ROOT=/scan
EXPOSE 8095
ENTRYPOINT ["/agents-check-text"]
