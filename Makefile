.PHONY: all build-all build-bundles build-web build-backend build-pc build-mobile run test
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

run:
	CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" cargo run --bin tutienpixel-server

test:
	CARGO_TARGET_DIR="$(CARGO_TARGET_DIR)" cargo test --all-targets
	cd frontend && npm run typecheck && npm run test:security && npm run test:packaging && npm run test:bootstrap && npm run test:pricing && npm run test:market && npm run test:activities && npm run test:admin
