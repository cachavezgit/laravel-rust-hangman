FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /src/target/release/hangman /app/hangman
COPY resources ./resources
COPY public ./public
RUN mkdir -p storage && useradd -r app && chown -R app /app/storage
USER app
ENV APP_ENV=production APP_DEBUG=false SESSION_DRIVER=cookie SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
CMD ["/app/hangman"]
