# The canon server image, ghcr.io/journeyworker/canon-server:<version>: one static binary (musl) and git, which `check` and
# `backup` run. Built from the repository root: docker build -f deploy/image/Dockerfile .
# The subcommands are `serve`, `prepare`, `check`, `sweep` and `backup`, each with `--config <file>`.

# The toolchain of rust-toolchain.toml, the image build-native.yml pins for its aarch64 musl row.
FROM rust:1.100.0-alpine3.24@sha256:de1e0058543a81ed7b046629167db587c67a94bdf37cce14eb27f0ec83baaffb AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY . .
RUN cargo build --locked --release -p canon-server --bin canon-server

FROM alpine:3.24
RUN apk add --no-cache git ca-certificates && adduser -D -u 1000 canon
COPY --from=build /src/target/release/canon-server /usr/local/bin/canon-server
USER canon
ENTRYPOINT ["/usr/local/bin/canon-server"]
CMD ["serve", "--config", "/etc/canon/canon-server.yaml", "--listen", "0.0.0.0:8080"]
