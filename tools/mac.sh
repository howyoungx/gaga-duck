#!/usr/bin/env bash
# Builds GAGA for the Mac, on a Mac: one program for both kinds of processors, in GAGA.app, zipped as site/GAGA-mac.zip.
# Needs Rust (rustup) and Apple's command line tools (xcode-select --install); no account, no certificate.
set -euo pipefail
cd "$(dirname "$0")/.."
[ "$(uname)" = Darwin ] || { echo 'Only a Mac can put this one together' >&2; exit 1; }
. tools/env.sh
for t in cargo lipo iconutil sips codesign ditto plutil; do
  command -v "$t" >/dev/null || { echo "$t is missing: rustup.rs has Rust, xcode-select --install the rest" >&2; exit 1; }
done
export MACOSX_DEPLOYMENT_TARGET=11.0
# Nobody needs to know where it was built.
sep=$'\x1f' # (There may be blanks in a path. The last one that fits counts.)
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$HOME=home$sep--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=cargo$sep--remap-path-prefix=$PWD=gaga"
targets=(aarch64-apple-darwin x86_64-apple-darwin)
if command -v rustup >/dev/null; then rustup target add "${targets[@]}"; fi
made=()
for t in "${targets[@]}"; do
  cargo build --release -p gaga-mac --target "$t"
  made+=("${CARGO_TARGET_DIR:-target}/$t/release/GAGA")
done

version="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' Cargo.toml)"
[ -n "$version" ] || { echo 'Cargo.toml does not say which version this is' >&2; exit 1; }
out=target/mac
app="$out/GAGA.app"
rm -rf "$out"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/zh-Hans.lproj" "$out/GAGA.iconset"
lipo -create "${made[@]}" -output "$app/Contents/MacOS/GAGA"
chmod 755 "$app/Contents/MacOS/GAGA"
if grep -a -q -E '/(Users|home)/[A-Za-z0-9._-]+/' "$app/Contents/MacOS/GAGA"; then
  echo 'The program tells where it was built' >&2
  exit 1
fi

# The icon is drawn by the duck itself: tools/icon.sh.
for s in 16 32 128 256 512; do
  sips -z $s $s crates/mac/res/icon.png --out "$out/GAGA.iconset/icon_${s}x$s.png" >/dev/null
  sips -z $((2 * s)) $((2 * s)) crates/mac/res/icon.png --out "$out/GAGA.iconset/icon_${s}x$s@2x.png" >/dev/null
done
iconutil -c icns "$out/GAGA.iconset" -o "$app/Contents/Resources/GAGA.icns"

cat >"$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>zh-Hans</string>
  <key>CFBundleDisplayName</key><string>GAGA</string>
  <key>CFBundleExecutable</key><string>GAGA</string>
  <key>CFBundleIconFile</key><string>GAGA</string>
  <key>CFBundleIdentifier</key><string>com.nm-technology.gaga</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleLocalizations</key><array><string>zh-Hans</string></array>
  <key>CFBundleName</key><string>GAGA</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleSupportedPlatforms</key><array><string>MacOSX</string></array>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.entertainment</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSHumanReadableCopyright</key><string>MIT, https://github.com/howyoungx/gaga-duck</string>
  <key>NSPrincipalClass</key><string>NSApplication</string>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict>
</plist>
PLIST
printf 'CFBundleName = "GAGA";\nCFBundleDisplayName = "GAGA";\n' >"$app/Contents/Resources/zh-Hans.lproj/InfoPlist.strings"
printf 'APPL????' >"$app/Contents/PkgInfo"
plutil -lint "$app/Contents/Info.plist"
cp LICENSE "$app/Contents/Resources/LICENSE.txt"
cp docs/第三方许可.txt "$app/Contents/Resources/third-party-licenses.txt"

# Without this an Apple processor runs nothing at all. (Not Apple's own seal: that costs money. So people are asked once.)
xattr -cr "$app"
codesign --force --deep -s - "$app"
codesign --verify --deep --strict "$app"
lipo -info "$app/Contents/MacOS/GAGA"
mkdir -p site
rm -f site/GAGA-mac.zip
ditto -c -k --keepParent "$app" site/GAGA-mac.zip
ls -la site/GAGA-mac.zip "$app/Contents/MacOS/GAGA"
