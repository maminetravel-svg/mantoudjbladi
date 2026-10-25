# 01 — Repo setup and cleanup

Goal: a clean monorepo where the old code is quarantined in `legacy/` and the new skeleton builds.

## 1.1 Archive the legacy code
**Depends on:** —
**Steps**
1. Create branch `rebuild`.
2. `git mv` into `legacy/`: `src/ backend/ android/ public/ index.html vite.config.ts vitest.config.ts tailwind.config.js postcss.config.js tsconfig*.json package*.json capacitor.config.ts .env.capacitor ecosystem.config.js nginx.conf deploy.sh VPS_SETUP.md playstore-package/`.
3. Move one-off scripts to `legacy/scripts/`: `check_db.*, copy_*.{cjs,js,ps1}, fix-admin.js, test-login.js, extract_apk.ps1, backend/test_gemini.cjs`.
4. Move reference data to `server/seed-data/`: `wilaya et commine .txt` → `wilayas-communes.txt`; folders `المنتجات الفلاحية/` → `crop-types/`, `معدات الري/` → `equipment-types/` (keep images as seed source).
5. Move brand assets to `packages/ui/assets/brand/`: `logo_mfb.png` (delete duplicate `logo mfb.png` after checking they're identical with `cmp`).
6. Delete `Capture d'écran 2026-03-25 084752.png` after confirming nothing references it (`grep -r "Capture"`).
7. **Security:** read `OTP SERVER.txt`; if it contains credentials, record that they must be **rotated**, move non-secret info into `docs/sms-gateway.md`, delete the file, and add it to `.gitignore`. Note: it remains in git history — rotate anyway.
8. Check `android/` for `debug.keystore` and `google-services.json`: they are committed. Keep the debug keystore only if intentionally shared (ADR); never commit a release keystore.

**Acceptance:** repo root contains only `apps/ packages/ server/ infra/ legacy/ docs/ plan/ GLOSSARY.md AGENTS.md README.md justfile` + config dotfiles. `legacy/` untouched otherwise.

## 1.2 Workspace tooling
**Steps**
1. Root `package.json` (private) + `pnpm-workspace.yaml` listing `apps/*`, `packages/*`. Node 22 LTS via `.nvmrc`; `packageManager` field pins pnpm.
2. `server/Cargo.toml` workspace with members under `crates/`; `rust-toolchain.toml` pins stable; `edition = "2024"`.
3. `justfile` recipes: `dev` (db + api + mobile dev), `test`, `lint`, `fmt`, `gen-api`, `db-reset`, `apk`, `web-build`.
4. Formatting/lint: Prettier + `prettier-plugin-svelte` + `prettier-plugin-tailwindcss`; ESLint flat config with `eslint-plugin-svelte`; `cargo fmt`, `cargo clippy -- -D warnings`.
5. Pre-commit with lefthook: fmt + lint on staged files.
6. `.editorconfig`, root `.gitignore` (node_modules, target, .env, *.keystore except debug, build outputs).
7. `infra/docker-compose.dev.yml` with `postgis/postgis:17-3.5` on port 5432 and a named volume.

**Acceptance:** `just lint` and `just test` succeed on the empty skeleton; `docker compose -f infra/docker-compose.dev.yml up -d` gives a DB where `SELECT postgis_version();` works.

## 1.3 AGENTS.md
Write `AGENTS.md` (≤ 80 lines) for AI agents: read GLOSSARY + ADRs first, conventions from `00-overview.md`, command list, "never hand-edit `packages/api-client`", "logical CSS properties only", "every string via i18n", "run `just test` before finishing".

## 1.4 ADRs to write now
- `0002-clean-rebuild.md` — no users, so rebuild instead of migrate; legacy kept read-only until v1.
- `0003-postgres-postgis.md` — relational data + geo queries; replaces MongoDB.
- `0004-sveltekit-tauri.md` — Svelte 5 for small bundles on low-end Android webviews; replaces React+Capacitor.
- `0005-media-on-vps-r2-ready.md` — images on VPS behind `MediaStore`; R2 when scaling.
- `0006-youtube-links-for-video.md` — no video hosting; embed YouTube links from the channel.
