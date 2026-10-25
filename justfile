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
    bun run fmt
    cd server && cargo fmt

lint:
    bun run lint
    cd server && cargo fmt --check && cargo clippy --all-targets --features api/s3 -- -D warnings

test:
    bun run test
    cd server && cargo test

# run migrations + seed reference data (idempotent)
seed:
    cd server && cargo run -q -p db --bin seed

# drop and recreate the dev database, then seed
db-reset: db-up
    docker compose -f infra/docker-compose.dev.yml exec -T postgres psql -q -U mfb -d postgres -c "DROP DATABASE IF EXISTS mfb WITH (FORCE)" -c "CREATE DATABASE mfb"
    just seed

# regenerate openapi.json and the typed TS client
gen-api:
    cd server && cargo run -q -p api -- --print-openapi > ../packages/api-client/openapi.json
    bun run --filter @mfb/api-client gen
    bunx prettier --write packages/api-client
