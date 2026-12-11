# Maintainer: Octávio Filipe Pereira Gonçalves CT7BFV <ct7bfv at gmail dot com>
# Code & Powered by: Octávio Filipe Pereira Gonçalves / CT7BFV
# © 2026 Octávio Filipe Pereira Gonçalves — Todos os direitos reservados
# Licença GPL v3 (https://www.gnu.org/licenses/gpl-3.0.pt-br.html | https://www.gnu.org/licenses/gpl-3.0.html.en)
# LogBeamLink for Arch Linux (AUR), built from the code of the release on GitHub, with the same pieces as the .deb:
# the program, the menu entry, the icons and the licences. Built and checked by .github/workflows/linux.yml.

pkgname=logbeamlink
pkgver=1.3.1
pkgrel=1
pkgdesc="Client for the EchoLink® network"
arch=('x86_64')
url="https://logbeam.org/logbeamlink/"
license=('GPL-3.0-or-later')
depends=('alsa-lib' 'cairo' 'glib2' 'glibc' 'gsm' 'gtk4' 'hicolor-icon-theme' 'libgcc' 'pango')
makedepends=('cargo')
# Cargo.toml already strips the program: no -debug package. No LTO from makepkg either: its -flto C objects (of ring,
# the HTTPS of rustls) can't be read by the linker Rust uses (lld), and the program doesn't link.
options=('!debug' '!lto')
# the network test when installing (UDP 5198 and 5199 from the EchoLink server), kept in /var/lib/logbeamlink
install=logbeamlink.install
optdepends=('noto-fonts-emoji: country flags'
            'libnotify: desktop notifications')
source=("$pkgname-$pkgver.tar.gz::https://github.com/octaviofilipepereira/LogBeamLink/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('2b8cbfc13f1aca3c652559b41bce27149065d409be37d6fa216d28ae44ac0b84')

prepare() {
  cd "LogBeamLink-$pkgver"
  export RUSTUP_TOOLCHAIN=stable
  cargo fetch --locked --target "$(rustc -vV | sed -n 's/host: //p')"
}

build() {
  cd "LogBeamLink-$pkgver"
  export RUSTUP_TOOLCHAIN=stable
  export CARGO_TARGET_DIR=target
  # the program says how to update in the way it was installed
  export LOGBEAMLINK_FORMATO=aur
  cargo build --frozen --release
}

check() {
  cd "LogBeamLink-$pkgver"
  export RUSTUP_TOOLCHAIN=stable
  export LOGBEAMLINK_FORMATO=aur
  cargo test --frozen --release
}

package() {
  cd "LogBeamLink-$pkgver"
  install -Dm755 target/release/logbeamlink "$pkgdir/usr/bin/logbeamlink"
  install -Dm644 packaging/org.logbeam.LogBeamLink.desktop "$pkgdir/usr/share/applications/org.logbeam.LogBeamLink.desktop"
  for i in packaging/icons/hicolor/*/apps/logbeamlink.png; do
    install -Dm644 "$i" "$pkgdir/usr/share/${i#packaging/}"
  done
  install -Dm644 data/cty.dat.LICENSE "$pkgdir/usr/share/licenses/$pkgname/cty.dat.LICENSE"
}
