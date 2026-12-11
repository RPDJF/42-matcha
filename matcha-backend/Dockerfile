# Builder Backend

FROM alpine:latest AS backend-builder

RUN apk add --no-cache rustup musl-dev build-base

WORKDIR /app/backend

RUN rustup-init -y --default-toolchain nightly --profile minimal

COPY crates ./crates
COPY Cargo.toml ./

ENV PATH="/root/.cargo/bin:${PATH}"


ARG APP_BUILD
RUN if [ "$APP_BUILD" = "release" ]; then \
      RUSTFLAGS="-Z threads=$(nproc)" cargo build --release && \
      cp -rf target/release/matcha-webapi matcha-webapi; \
    else \
      RUSTFLAGS="-Z threads=$(nproc)" cargo build && \
      cp -rf target/debug/matcha-webapi matcha-webapi; \
    fi

# Runner

FROM alpine:latest AS runtime

WORKDIR /app

COPY --from=backend-builder /app/backend/matcha-webapi ./matcha-webapi
COPY docker-entrypoint.sh ./docker-entrypoint.sh

EXPOSE 3000

RUN chmod +x ./docker-entrypoint.sh
ENTRYPOINT ["./docker-entrypoint.sh"]
