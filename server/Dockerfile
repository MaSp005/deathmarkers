FROM rust:1.98 AS builder
WORKDIR /usr/src/server
COPY . .
RUN cargo install --path .

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y openssl && rm -rf /var/lib/apt/lists/*
COPY --from=builder /usr/local/cargo/bin/deathmarkers-server /usr/local/bin/deathmarkers-server

ENV LISTEN_ADDRESS=0.0.0.0:8048
ENV DATABASE_URL=postgres://postgres/deathmarkers
ENV ALLOWED_GDPS=https://www.boomlings.com/database

ARG CREATED
ARG REVISION

LABEL org.opencontainers.image.url="https://deathmarkers.lol/"
LABEL org.opencontainers.image.source="https://codeberg.org/masp005/deathmarkers"
LABEL org.opencontainers.image.title="DeathMarkers"
LABEL org.opencontainers.image.description="GD death collection server"
LABEL org.opencontainers.image.authors="MaSp005 <hi@masp005.dev>"
LABEL org.opencontainers.image.licenses="MIT"
LABEL org.opencontainers.image.created=${CREATED}
LABEL org.opencontainers.image.revision=${REVISION}

EXPOSE 8048/tcp
CMD ["deathmarkers-server"]
