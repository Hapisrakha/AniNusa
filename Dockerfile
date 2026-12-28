FROM rust:1-slim-bookworm AS build
RUN apt-get update && apt-get install -y --no-install-recommends build-essential
WORKDIR /src
COPY . .
RUN cargo build --release -p aninusa-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates sqlite3
COPY --from=build /src/target/release/aninusa-server /usr/local/bin/
COPY server/schema.sql server/konten.sql /app/
# Database disimpan di /data (pasang disk permanen di sini).
WORKDIR /data
EXPOSE 8080
CMD ["sh", "-c", "cat /app/schema.sql /app/konten.sql | sqlite3 -bail aninusa.db && exec aninusa-server"]
