# Build stage
FROM rust:latest AS builder

WORKDIR /app
COPY . .
RUN cargo build --release --bin hikka

# Runtime stage
FROM alpine:latest

RUN apk add --no-cache ca-certificates libgcc

WORKDIR /app
COPY --from=builder /app/target/release/hikka .
COPY --from=builder /app/src/templates ./templates/

ENV DOCKER=1
ENV RUST_LOG=info

EXPOSE 8080

ENTRYPOINT ["/app/hikka"]
CMD ["--root", "/data"]
