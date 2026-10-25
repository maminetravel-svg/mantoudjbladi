set dotenv-load

# list recipes
default:
    @just --list

# start local Postgres + PostGIS
db-up:
    docker compose -f infra/docker-compose.dev.yml up -d --wait

db-down:
    docker compose -f infra/docker-compose.dev.yml down

fmt:
    pnpm fmt
    cd server && cargo fmt

lint:
    pnpm lint
    cd server && cargo fmt --check && cargo clippy --all-targets -- -D warnings

test:
    pnpm test
    cd server && cargo test
