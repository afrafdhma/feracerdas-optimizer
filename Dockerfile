FROM rust:1-bookworm AS build
WORKDIR /src
COPY optimizer/ ./
RUN cargo build --locked --release --bin kirimcerdas-optimizer
FROM debian:bookworm-slim
COPY --from=build /src/target/release/kirimcerdas-optimizer /usr/local/bin/optimizer
USER 65532
ENV OPTIMIZER_ADDR=0.0.0.0:8081
ENTRYPOINT ["optimizer"]
