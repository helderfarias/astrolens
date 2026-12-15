$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true

$prefix = "$env:RUNNER_TEMP/astro-deps"
vcpkg install 'cfitsio[core]:x64-windows' "--x-install-root=$prefix"
$deps = "$prefix/x64-windows"

choco install pkgconfiglite -y --no-progress
$env:PKG_CONFIG_PATH = "$deps/lib/pkgconfig"
$env:PATH = "$deps/bin;$env:PATH"
pkg-config --libs --cflags cfitsio

$fxc = Get-ChildItem 'C:/Program Files (x86)/Windows Kits/10/bin/*/x64/fxc.exe' |
    Sort-Object FullName -Descending | Select-Object -First 1
if (!$fxc) { throw 'Windows SDK FXC ausente' }
$env:GPUI_FXC_PATH = $fxc.FullName

cargo test --release --locked --workspace
cargo build --release --locked -p astrolens

New-Item -ItemType Directory -Path bin/AstroLens -Force
Copy-Item target/release/astrolens.exe bin/AstroLens/AstroLens.exe
Copy-Item "$deps/bin/*.dll" bin/AstroLens/
Copy-Item LICENSE,THIRD_PARTY_NOTICES.md bin/AstroLens/
Get-ChildItem "$deps/share/*/copyright" | ForEach-Object {
    Copy-Item $_.FullName "bin/AstroLens/$($_.Directory.Name)-LICENSE.txt"
}
Compress-Archive -Path bin/AstroLens -DestinationPath bin/AstroLens-Windows-x64.zip -Force
