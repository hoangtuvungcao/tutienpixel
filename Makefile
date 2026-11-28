.PHONY: all build-all build-bundles build-web build-backend build-pc build-mobile build-desktop-win ios-open run test test-postgres
CARGO_TARGET_DIR ?= $(CURDIR)/target

all: build-all

build-all:
	bash scripts/build-all.sh

build-bundles:
	bash scripts/build-all.sh --bundles-only

build-web:
	cd frontend && npm run build

build-backend:
	CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" cargo build --bins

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
	CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" cargo run --bin tutienpixel-server

test:
	CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" cargo test --all-targets
	cd frontend && npm run typecheck && npm test
	cd mobile && node --test tests/*.test.cjs

test-postgres:
	bash scripts/test-postgres.sh
