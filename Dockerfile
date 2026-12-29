# syntax=docker/dockerfile:1
# Frontend files, then a static binary, then an empty image that holds only the application.
ARG NODE_IMAGE=node:22-alpine
ARG RUST_IMAGE=rust:alpine

FROM ${NODE_IMAGE} AS assets
WORKDIR /app
COPY package.json package-lock.json vite.config.js ./
RUN npm ci
COPY resources resources
COPY public public
RUN npm run build

FROM ${RUST_IMAGE} AS build
RUN apk add --no-cache musl-dev
# Records the dependency list in the binary, so that scanners such as Trivy can check it.
RUN cargo install cargo-auditable --locked --version 0.7.8
WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs ./
COPY database database
COPY src src
RUN cargo auditable build --release --locked && mkdir -p /out/storage /out/database

FROM scratch
WORKDIR /app
COPY --from=build /app/target/release/chirper-laravel-rust ./
COPY --from=assets /app/public public
COPY resources/views resources/views
COPY --from=build --chown=65532:65532 /out/storage storage
COPY --from=build --chown=65532:65532 /out/database database
USER 65532:65532
ENV APP_ENV=production APP_DEBUG=false APP_BASE_PATH=/app SERVER_HOST=0.0.0.0 SERVER_PORT=8080 \
    DB_CONNECTION=sqlite DATABASE_URL=sqlite:///app/database/database.sqlite?mode=rwc DB_TIME_PRECISION=0 \
    SESSION_DRIVER=database CACHE_STORE=database
EXPOSE 8080
ENTRYPOINT ["/app/chirper-laravel-rust"]
