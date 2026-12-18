# Build from the instakob checkout with koblibs as a named context:
#   docker build --build-context koblibs=../koblibs -t ghcr.io/kobbler-media/instakob .

FROM node:26-alpine AS web
# Mirrors the dev layout (instakob/web next to koblibs) so "file:../../koblibs" resolves.
COPY --from=koblibs . /src/koblibs
WORKDIR /src/mono/web
COPY web/package.json web/package-lock.json ./
RUN --mount=type=cache,target=/root/.npm npm install
COPY web/ ./
RUN npm run build

FROM rust:1.100-slim-trixie AS server
WORKDIR /src
COPY server/Cargo.toml server/Cargo.lock ./
COPY server/src ./src
ARG INSTAKOB_KOBBLER_TAG=latest
ARG INSTAKOB_KOBLOAD_TAG=latest
ENV INSTAKOB_KOBBLER_TAG=${INSTAKOB_KOBBLER_TAG} INSTAKOB_KOBLOAD_TAG=${INSTAKOB_KOBLOAD_TAG}
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked && cp target/release/instakob /usr/local/bin/instakob

FROM docker:29-cli AS dockercli

FROM debian:trixie-slim
LABEL org.opencontainers.image.source="https://github.com/Kobbler-Media/instakob"
LABEL org.opencontainers.image.description="Sets up Kobbler and Kobload with a web wizard"
COPY --from=dockercli /usr/local/bin/docker /usr/local/bin/docker
COPY --from=dockercli /usr/local/libexec/docker/cli-plugins/docker-compose /usr/local/libexec/docker/cli-plugins/docker-compose
COPY --from=server /usr/local/bin/instakob /usr/local/bin/instakob
COPY --from=web /src/mono/web/build /app/web
COPY install.sh /app/install.sh
# Inside the container it listens on every interface; the bootstrap script decides what the
# host publishes (loopback unless --lan).
ENV INSTAKOB_BIND=0.0.0.0 INSTAKOB_PORT=8099 INSTAKOB_WEB_DIR=/app/web
EXPOSE 8099
ENTRYPOINT ["/usr/local/bin/instakob"]
