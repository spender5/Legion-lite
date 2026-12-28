# Local PKGBUILD: build from this checkout.  Usage:  cd packaging && makepkg -si
pkgname=legion-lite
pkgver=2.1.2
pkgrel=1
pkgdesc='Native control center for Lenovo Legion laptops on Linux'
arch=('x86_64')
license=('GPL-2.0-or-later')
depends=('polkit' 'libxkbcommon' 'libglvnd')
makedepends=('cargo' 'gcc')
optdepends=('lenovolegionlinux-dkms-git: kernel module this app talks to (required unless your kernel ships it)'
            'wayland: Wayland sessions'
            'libx11: X11 sessions'
            'nvidia-utils: nvidia-smi for the GPU usage gauge')
options=('!lto')   # Cargo already does LTO

build() {
    cd "$startdir/../gui"
    export CARGO_TARGET_DIR="$srcdir/target"
    cargo build --release --locked

    cd "$startdir/../core"
    export CARGO_TARGET_DIR="$srcdir/target-core"
    cargo build --release --locked
}

package() {
    # GUI runs as the normal user; writes go through the polkit helper.
    install -Dm755 "$srcdir/target/release/legion-lite" \
        "$pkgdir/usr/bin/legion-lite"
    install -Dm755 "$srcdir/target/release/legion-helper" \
        "$pkgdir/usr/bin/legion-helper"
    install -Dm644 "$startdir/org.legionlite.helper.policy" \
        "$pkgdir/usr/share/polkit-1/actions/org.legionlite.helper.policy"
    install -Dm644 "$startdir/legion-lite.desktop" \
        "$pkgdir/usr/share/applications/legion-lite.desktop"
    install -Dm644 "$startdir/legion-lite.svg" \
        "$pkgdir/usr/share/icons/hicolor/scalable/apps/legion-lite.svg"
    install -Dm644 "$startdir/legion-lite.png" \
        "$pkgdir/usr/share/icons/hicolor/256x256/apps/legion-lite.png"
    install -Dm644 "$startdir/../LICENSE" \
        "$pkgdir/usr/share/licenses/$pkgname/LICENSE"

    # Dependency-free terminal tool from the core crate.
    install -Dm755 "$srcdir/target-core/release/legion-cli" \
        "$pkgdir/usr/bin/legion-cli"
}
