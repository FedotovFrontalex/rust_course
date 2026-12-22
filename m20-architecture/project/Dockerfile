FROM rust:1-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
COPY --from=builder /app/target/release/tasks-release /usr/local/bin/tasks-release
ENTRYPOINT ["tasks-release"]
