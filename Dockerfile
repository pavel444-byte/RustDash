FROM rust:1.96-alpine AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY server/sqlite.sql server/sqlite.sql
COPY src/ src/
RUN --mount=type=secret,id=cargo_ca \
    if [ -f /run/secrets/cargo_ca ]; then export CARGO_HTTP_CAINFO=/run/secrets/cargo_ca; fi; \
    cargo build --release --locked

FROM alpine:3.24
RUN addgroup -g 10001 gdps && adduser -D -H -u 10001 -G gdps gdps \
    && mkdir /data && chown gdps:gdps /data
COPY --from=build /build/target/release/rustdash /usr/local/bin/rustdash
COPY --chmod=755 docker/entrypoint-rust.sh /usr/local/bin/rustdash-entrypoint
ENV GDPS_DATA_DIR=/data
USER 10001:10001
EXPOSE 8080
STOPSIGNAL SIGTERM
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --start-interval=1s \
    CMD wget -Y off -q -T 2 -O /dev/null "http://127.0.0.1:${PORT:-8080}/healthz" || exit 1
ENTRYPOINT ["/usr/local/bin/rustdash-entrypoint"]
