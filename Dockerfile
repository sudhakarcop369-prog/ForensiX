FROM rust:1.85-slim AS builder
WORKDIR /src
COPY . .
RUN cargo build --release -p forensix

FROM debian:bookworm-slim
COPY --from=builder /src/target/release/forensix /usr/local/bin/forensix
USER 65532:65532
ENTRYPOINT ["forensix"]
