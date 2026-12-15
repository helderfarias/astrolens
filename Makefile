APP := bin/AstroLens.app
VERSION := $(shell awk -F '"' '/^version = / {print $$2; exit}' Cargo.toml)
PROFILE ?= release
OUT := target/$(if $(filter dev,$(PROFILE)),debug,$(PROFILE))

.PHONY: build run fmt check test macos windows licenses

build:
	cargo build --locked --workspace

run:
	cargo run --locked -p astrolens -- $(ARGS)

fmt:
	cargo fmt --all

check:
	cargo fmt --all -- --check
	cargo clippy --locked --workspace --all-targets -- -D warnings

test: check
	cargo test --locked --workspace

licenses:
	cargo fetch --locked
	cargo deny --locked check licenses
	python3 packaging/notices.py

macos:
	cargo build --locked -p astrolens --profile $(PROFILE)
	mkdir -p $(APP)/Contents/MacOS $(APP)/Contents/Resources
	cp LICENSE THIRD_PARTY_NOTICES.md $(APP)/Contents/Resources/
	cp assets/AstroLens.icns $(APP)/Contents/Resources/
	sed 's/@VERSION@/$(VERSION)/g' packaging/macos/Info.plist > $(APP)/Contents/Info.plist
	plutil -lint $(APP)/Contents/Info.plist
	install -m 755 $(OUT)/astrolens $(APP)/Contents/MacOS/astrolens
	codesign --force --sign - $(APP)
	codesign --verify --strict $(APP)

windows:
	cargo build --locked -p astrolens --release --target x86_64-pc-windows-msvc
	mkdir -p bin
	cp target/x86_64-pc-windows-msvc/release/astrolens.exe bin/AstroLens.exe
