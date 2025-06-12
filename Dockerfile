FROM rust:1.87.0

WORKDIR /usr/src/myapp
COPY . .

RUN cargo install --path .

CMD ["cargo", "run"]