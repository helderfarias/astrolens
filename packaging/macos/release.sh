#!/bin/bash
set -euo pipefail

[[ "$(uname -m)" == arm64 ]]
make macos

app=bin/AstroLens.app
exe="$app/Contents/MacOS/astrolens"
lib=$(otool -L "$exe" | awk '/\/libcfitsio.*dylib / { print $1 }')
test -f "$lib"
dest="$app/Contents/Frameworks/libcfitsio.dylib"

mkdir -p "$app/Contents/Frameworks"
install -m 755 "$lib" "$dest"
cp packaging/macos/CFITSIO-LICENSE.txt LICENSE "$app/Contents/Resources/"

install_name_tool -id @rpath/libcfitsio.dylib "$dest"
install_name_tool -change "$lib" @executable_path/../Frameworks/libcfitsio.dylib "$exe"
for file in "$exe" "$dest"; do
  lipo "$file" -verify_arch arm64
  otool -L "$file" | awk 'NR > 1 && $1 !~ /^(\/usr\/lib\/|\/System\/|@)/ { print $1; exit 1 }'
done

codesign --force --sign - "$dest"
codesign --force --sign - "$app"
codesign --verify --deep --strict "$app"
ditto -c -k --keepParent "$app" bin/AstroLens-macOS-arm64.zip
