#!/bin/sh
# Install the sloplens release binary on Linux or macOS.
#
#   curl -fsSL https://raw.githubusercontent.com/giolabs/sloplens/main/install.sh | sh
#
# SLOPLENS_VERSION      release tag to install, e.g. v0.2.0 (default: latest)
# SLOPLENS_INSTALL_DIR  target directory (default: ~/.local/bin)

set -eu

fail() {
  echo "sloplens install: $*" >&2
  exit 1
}

detect_target() {
  os=$(uname -s)
  arch=$(uname -m)
  case "$arch" in
    x86_64 | amd64) arch=x86_64 ;;
    arm64 | aarch64) arch=aarch64 ;;
    *) fail "no prebuilt binary for $os $arch; build from source with cargo" ;;
  esac
  case "$os" in
    Darwin) echo "$arch-apple-darwin" ;;
    Linux)
      if ldd --version 2>&1 | grep -qi musl; then
        fail "the prebuilt binaries need glibc and this system uses musl; build from source with cargo"
      fi
      echo "$arch-unknown-linux-gnu"
      ;;
    *) fail "no prebuilt binary for $os; on Windows use install.ps1" ;;
  esac
}

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  elif command -v shasum >/dev/null 2>&1; then
    shasum -a 256 "$1" | cut -d' ' -f1
  else
    fail "sha256sum or shasum is required to verify the download"
  fi
}

# Everything runs from main so a truncated download of this script does nothing.
main() {
  command -v curl >/dev/null 2>&1 || fail "curl is required"
  target=$(detect_target)
  version="${SLOPLENS_VERSION:-latest}"
  dir="${SLOPLENS_INSTALL_DIR:-$HOME/.local/bin}"
  releases="https://github.com/giolabs/sloplens/releases"
  if [ "$version" = "latest" ]; then
    url="$releases/latest/download/sloplens-$target.tar.gz"
  else
    url="$releases/download/$version/sloplens-$target.tar.gz"
  fi

  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  echo "Downloading sloplens ($version, $target)"
  curl -fsSL "$url" -o "$tmp/sloplens.tar.gz" || fail "could not download $url"
  curl -fsSL "$url.sha256" -o "$tmp/sha256" || fail "could not download $url.sha256"
  expected=$(cut -d' ' -f1 "$tmp/sha256")
  actual=$(sha256 "$tmp/sloplens.tar.gz")
  [ "$expected" = "$actual" ] || fail "checksum mismatch: expected $expected, got $actual"

  tar xzf "$tmp/sloplens.tar.gz" -C "$tmp"
  mkdir -p "$dir"
  # Check the new binary before it replaces a working one; the rename is safe
  # even while the old binary is running.
  new="$dir/.sloplens.new"
  cp "$tmp/sloplens-$target/sloplens" "$new"
  chmod 755 "$new"
  if ! installed=$("$new" --version); then
    rm -f "$new"
    fail "the prebuilt binary does not run on this system (Linux needs glibc 2.39 or newer); build from source with cargo"
  fi
  mv -f "$new" "$dir/sloplens"
  echo "Installed $installed to $dir/sloplens"

  case ":$PATH:" in
    *":$dir:"*) ;;
    *)
      echo "$dir is not on your PATH. Add this line to your shell profile:"
      echo "  export PATH=\"$dir:\$PATH\""
      ;;
  esac
}

main "$@"
