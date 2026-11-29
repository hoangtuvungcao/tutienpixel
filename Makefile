.PHONY: all build-all build-bundles build-web build-backend release-backend build-pc build-mobile build-desktop-win ios-open run test test-postgres
CARGO_TARGET_DIR ?= $(CURDIR)/target

all: build-all

build-all:
	bash scripts/build-all.sh

build-bundles:
	bash scripts/build-all.sh --bundles-only

build-web:
	cd frontend && npm run build

build-backend:
	CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" cargo build --locked --bin tutienpixel-server

release-backend:
	CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" cargo build --locked --release --bin tutienpixel-server

build-pc: build-web
	node scripts/package-pc.mjs

build-mobile: build-web
	node scripts/package-mobile.mjs

build-desktop-win:
	cd desktop && npm ci && npm run build:win

ios-open:
	@if [ "$$(uname -s)" != "Darwin" ]; then echo "iOS build requires macOS and Xcode." >&2; exit 2; fi
	cd mobile && ( [ -d ios ] || npx cap add ios ) && npm run ios:open

run:
	CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" cargo run --locked --bin tutienpixel-server

test:
	CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" env -u DATABASE_URL -u THIENDAOH5_TEST_DATABASE_URL -u GAME2_TEST_DATABASE_URL cargo test --locked --all-targets
	cd frontend && npm run typecheck && npm test
	cd mobile && node --test tests/*.test.cjs
	node --test scripts/*.test.mjs

test-postgres:
	bash scripts/test-postgres.sh
	bash scripts/test-postgres.sh postgres_storage::tests::real_postgres_weekly_closed_standings_survive_deletion_restart_and_sql_rollbacks
