# Maintainer: bad-cyber
pkgname=eyooso-control
pkgver=0.3.0
pkgrel=1
pkgdesc="Cross-platform configuration utility (GUI + CLI) for E-YOOSO X-11 gaming mouse"
arch=('x86_64')
url="https://github.com"
license=('MIT')
depends=('hidapi' 'libxkbcommon' 'wayland' 'mesa' 'gtk3' 'libayatana-appindicator')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::https://github.com")
sha256sums=('SKIP')

build() {
  cd "$srcdir/$pkgname-$pkgver"
  cargo build --release --locked
}

package() {
  cd "$srcdir/$pkgname-$pkgver"
  install -Dm755 "target/release/eyooso-control" "$pkgdir/usr/bin/eyooso-control"
  install -Dm644 "99-eyooso-x11.rules" "$pkgdir/usr/lib/udev/rules.d/99-eyooso-x11.rules"
  install -Dm644 "LICENSE" "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
