FROM rust:1.100.1-trixie AS chef

RUN cargo install cargo-chef --locked

WORKDIR /app

FROM chef AS planner

COPY . .

RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder

COPY --from=planner /app/recipe.json recipe.json

RUN cargo chef cook --release --recipe-path recipe.json

COPY ./Cargo.lock ./Cargo.lock
COPY ./Cargo.toml ./Cargo.toml
COPY ./templates ./templates
COPY ./src ./src

RUN cargo build --release

FROM debian:trixie-slim AS runner

WORKDIR /app

RUN groupadd --system --gid 10001 app \
    && useradd --system --uid 10001 --gid app --no-create-home --shell /usr/sbin/nologin app

COPY --from=builder /app/target/release/travel-plans ./travel-plans
COPY ./public ./public

USER 10001:10001

EXPOSE 3000

CMD [ "./travel-plans" ]
