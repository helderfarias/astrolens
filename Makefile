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
