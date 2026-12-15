.PHONY: build run test race macos

build:
	go build -o bin/astrolens .

run:
	go run .

test:
	go vet ./...
	go test ./...

race:
	go test -race ./...

macos: build
	mkdir -p bin/AstroLens.app/Contents/MacOS bin/AstroLens.app/Contents/Resources
	cp assets/AstroLens.icns bin/AstroLens.app/Contents/Resources/
	cp packaging/Info.plist bin/AstroLens.app/Contents/
	cp bin/astrolens bin/AstroLens.app/Contents/MacOS/
	codesign --force --sign - bin/AstroLens.app
	codesign --verify --strict bin/AstroLens.app

.PHONY: windows
windows: icon_windows_amd64.syso
	mkdir -p bin
	GOOS=windows GOARCH=amd64 CGO_ENABLED=1 CC=x86_64-w64-mingw32-gcc CXX=x86_64-w64-mingw32-g++ go build -trimpath -ldflags="-s -w -H windowsgui -extldflags=-static" -o bin/AstroLens.exe .
	zip -j bin/AstroLens-Windows-x64.zip bin/AstroLens.exe

icon_windows_amd64.syso: packaging/astrolens.rc assets/AstroLens.ico
	x86_64-w64-mingw32-windres -I . -i $< -O coff -o $@

.PHONY: rust-run rust-test rust-macos
rust-run:
	cd rust && cargo run --locked

rust-test:
	cd rust && cargo fmt --check && cargo clippy --all-targets --locked -- -D warnings && cargo test --locked

RUST_APP := bin/AstroLens-Rust.app
rust-macos:
	cd rust && cargo build --locked
	mkdir -p $(RUST_APP)/Contents/MacOS $(RUST_APP)/Contents/Resources
	cp assets/AstroLens.icns $(RUST_APP)/Contents/Resources/
	cp rust/target/debug/astrolens $(RUST_APP)/Contents/MacOS/
	cp packaging/Info.plist $(RUST_APP)/Contents/
	plutil -replace CFBundleIdentifier -string com.helderfaris.astrolens.rust $(RUST_APP)/Contents/Info.plist
	plutil -replace CFBundleName -string AstroLens-Rust $(RUST_APP)/Contents/Info.plist
	plutil -replace CFBundleShortVersionString -string 0.1.0 $(RUST_APP)/Contents/Info.plist
	codesign --force --sign - $(RUST_APP)
	codesign --verify --strict $(RUST_APP)
