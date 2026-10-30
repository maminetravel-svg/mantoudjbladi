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

# run the API (dev, logs to var/api.log for e2e OTP lookup)
api:
    mkdir -p var && cd server && cargo run -p api 2>&1 | tee ../var/api.log

# mobile app in the browser at :5173
mobile:
    cd apps/mobile && bun run dev

# mobile app on a connected Android device/emulator
mobile-android:
    cd apps/mobile && bunx tauri android dev

# debug APK (arm64)
apk:
    cd apps/mobile && bunx tauri android build --debug --apk --target aarch64

# website at :5174
web:
    cd apps/web && bun run dev

# Playwright e2e against `just api` + the mobile dev server
e2e:
    cd apps/mobile && E2E_API_LOG=../../var/api.log bunx playwright test

# API docker image
docker-api:
    docker build -t mantoudj-bladi-api server
