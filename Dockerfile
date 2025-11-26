FROM rustlang/rust:nightly-slim AS builder
WORKDIR /app
COPY . .

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release && \
    cp target/release/veritas-signum-backend /app/veritas-signum-backend

FROM gcr.io/distroless/cc-debian12
WORKDIR /
COPY --from=builder /app/veritas-signum-backend /
COPY .env .

CMD ["./veritas-signum-backend"]
