#!/bin/sh
set -eu
bin=${1:-target/release/nevisa-desktop}
root=$(mktemp -d)
mkdir -p "$root/DEBIAN" "$root/usr/share/applications" dist
install -Dm755 "$bin" "$root/usr/bin/nevisa-desktop"
cat > "$root/DEBIAN/control" <<EOF
Package: nevisa-desktop
Version: 0.7.1
Architecture: $(dpkg --print-architecture)
Maintainer: Nevisa <nevisa@localhost>
Depends: libasound2, libxkbcommon0, libx11-6, libxcursor1, libfontconfig1, xdg-desktop-portal
Description: Offline Persian and English speech recognition
EOF
cat > "$root/usr/share/applications/nevisa.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=نویسا (Nevisa)
Icon=nevisa-desktop
StartupWMClass=nevisa-desktop
Exec=nevisa-desktop
Categories=AudioVideo;Audio;
Terminal=false
EOF
install -Dm644 assets/lucide-LICENSE "$root/usr/share/doc/nevisa-desktop/lucide-LICENSE"
install -Dm644 assets/inter-LICENSE "$root/usr/share/doc/nevisa-desktop/inter-LICENSE"
install -Dm644 package/nevisa-background.desktop "$root/etc/xdg/autostart/nevisa-background.desktop"
install -Dm644 assets/nevisa.svg "$root/usr/share/icons/hicolor/scalable/apps/nevisa-desktop.svg"
install -Dm644 assets/nevisa.png "$root/usr/share/icons/hicolor/512x512/apps/nevisa-desktop.png"
install -Dm644 vendor/tinyasr/LICENSE "$root/usr/share/doc/nevisa-desktop/tinyasr-LICENSE"
dpkg-deb --root-owner-group -Zgzip --build "$root" dist/nevisa-linux.deb
