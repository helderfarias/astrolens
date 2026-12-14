.PHONY: build run test race macos
build:
	go build -o bin/fitsview .

run:
	go run .

test:
	go vet ./...
	go test ./...

race:
	go test -race ./...

macos: build
	mkdir -p bin/FitsView.app/Contents/MacOS
	cp packaging/Info.plist bin/FitsView.app/Contents/
	cp bin/fitsview bin/FitsView.app/Contents/MacOS/
	codesign --force --sign - bin/FitsView.app
	codesign --verify --strict bin/FitsView.app
