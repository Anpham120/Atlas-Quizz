FROM node:24.23.0-bookworm-slim AS frontend
WORKDIR /src
COPY package.json package-lock.json ./
RUN npm ci
COPY tsconfig.json vite.config.ts ./
COPY resources ./resources
COPY public ./public
RUN npm run build

FROM rust:1.99.0-bookworm AS backend
ARG BUILD_JOBS=2
ENV RUSTUP_TOOLCHAIN=1.99.0
WORKDIR /src
COPY .cargo ./.cargo
COPY Cargo.toml Cargo.lock build.rs rust-toolchain.toml ./
COPY database ./database
COPY src ./src
RUN cargo build --release --locked --jobs "${BUILD_JOBS}" --target-dir target

FROM ubuntu:24.04
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
ARG VCS_REF
ARG ATLAS_SOURCE_ID
LABEL org.opencontainers.image.source="https://github.com/Anpham120/Atlas-Quizz" \
      org.opencontainers.image.revision="${VCS_REF}" \
      io.atlasquizz.source="${ATLAS_SOURCE_ID}"
WORKDIR /app
COPY --from=backend /src/target/release/atlas-quizz ./atlas-quizz
COPY --from=frontend /src/public/build ./public/build
COPY --chown=65534:65534 resources/views ./resources/views
COPY --chown=65534:65534 public/atlas.svg ./public/atlas.svg
COPY --chown=65534:65534 public/fonts ./public/fonts
COPY --chown=65534:65534 database/grants.sql ./database/grants.sql
USER 65534:65534
ENTRYPOINT ["/app/atlas-quizz"]
