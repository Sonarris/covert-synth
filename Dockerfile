FROM rust:1.85-alpine AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN cargo build --release --workspace

FROM alpine:3.21
RUN adduser -D -u 10001 sonarris
USER 10001
WORKDIR /data
COPY --from=builder /app/target/release/agent-mcp /usr/local/bin/covert-synth
EXPOSE 9092
ENTRYPOINT ["/usr/local/bin/covert-synth"]
