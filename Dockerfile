FROM rust:1.98.1

WORKDIR /usr/src/rust-backend
COPY . .

RUN cargo install --path .

CMD ["main"]

