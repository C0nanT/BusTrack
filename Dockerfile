# syntax=docker/dockerfile:1
# One image for every service in compose.yaml: web, queue, scheduler and the migrate step.

FROM node:24-bookworm-slim AS assets
WORKDIR /app
COPY package.json package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm ci
COPY . .
RUN npm run build

# Toolchain only, for compose.dev.yaml: the source is mounted, never copied.
FROM rust:1.100-bookworm AS dev
COPY --from=assets /usr/local/bin/node /usr/local/bin/node
COPY --from=assets /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm
ARG UID=1000
ARG GID=1000
# Named volumes copy the owner of these directories when first created.
RUN mkdir -p /app/node_modules /app/target /usr/local/cargo/registry /usr/local/cargo/git /usr/local/cargo/build \
    && chown -R "${UID}:${GID}" /app /usr/local/cargo
ENV HOME=/tmp CARGO_BUILD_JOBS=8
USER ${UID}:${GID}
WORKDIR /app

FROM rust:1.100-bookworm AS binary
WORKDIR /app
# Parallel rustc jobs. Keeps the desktop responsive during builds; raise with
# `docker compose build --build-arg CARGO_BUILD_JOBS=16`.
ARG CARGO_BUILD_JOBS=8
ENV CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS}
COPY . .
# .cargo/config.toml puts intermediate artifacts in {cargo-cache-home}/build,
# so that dir must be cached too, or every build recompiles all dependencies.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/usr/local/cargo/build \
    --mount=type=cache,target=/app/target \
    cargo build --release \
    && cp target/release/bus-track /usr/local/bin/bus-track

FROM debian:bookworm-slim
ENV TZ=America/Sao_Paulo \
    APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tzdata \
    && rm -rf /var/lib/apt/lists/*

ARG UID=1000
ARG GID=1000
RUN groupadd --gid "${GID}" app \
    && useradd --uid "${UID}" --gid "${GID}" --no-create-home --shell /usr/sbin/nologin app

WORKDIR /app
COPY --from=binary /usr/local/bin/bus-track /usr/local/bin/bus-track
COPY public/ public/
COPY --from=assets /app/public/build/ public/build/
COPY resources/views/ resources/views/
COPY --chown=app:app storage/ storage/

USER app
EXPOSE 8000
CMD ["bus-track", "serve"]
