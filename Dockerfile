FROM node:22-alpine AS web
WORKDIR /app/web
COPY web/package.json web/package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY web/ ./
RUN npm run build

FROM rust:1-bookworm AS server
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY changelog ./changelog
COPY --from=web /app/web/dist ./web/dist
RUN cargo build --release -p wasmline-ui-server

FROM debian:bookworm-slim
RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates \
  && rm -rf /var/lib/apt/lists/* \
  && useradd --create-home --uid 10001 wasmline
COPY --from=server /app/target/release/wasmline-ui /usr/local/bin/wasmline-ui
ENV WASMLINE_HOME=/data
RUN mkdir -p /data && chown -R wasmline:wasmline /data
USER wasmline
VOLUME ["/data"]
EXPOSE 3475
HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD ["wasmline-ui", "status", "--addr", "127.0.0.1:3475"]
ENTRYPOINT ["wasmline-ui", "--host", "0.0.0.0", "--port", "3475"]
