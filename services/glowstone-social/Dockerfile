FROM rust:1.88-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.toml
COPY crates crates
COPY services/glowstone-social services/glowstone-social
RUN cargo build --release -p glowstone-social

FROM debian:bookworm-slim
RUN useradd --system --create-home --uid 10001 glowstone && mkdir -p /var/lib/glowstone-social && chown -R glowstone:glowstone /var/lib/glowstone-social
COPY --from=build /src/target/release/glowstone-social /usr/local/bin/glowstone-social
USER glowstone
ENV GLOWSTONE_SOCIAL_BIND=0.0.0.0:8080
ENV GLOWSTONE_SOCIAL_DB=/var/lib/glowstone-social/social.sqlite3
EXPOSE 8080
VOLUME ["/var/lib/glowstone-social"]
ENTRYPOINT ["/usr/local/bin/glowstone-social"]
