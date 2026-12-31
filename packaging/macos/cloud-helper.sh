#!/bin/bash
# Ship the official OAuth helper as a separate executable. Verify the pinned ZIP even on cache hits.
set -euo pipefail
target=$1
bundle=$2
case "$(uname -m)" in
  arm64) arch=arm64; hash=f8a11796fca19cf93e8f2ea9975c63ce976b48975af3f3ccf734441479eac292 ;;
  x86_64) arch=amd64; hash=e87e6578a46f1f4fc6c47f06cc998b738c6ef4499ead8409f1a85fef63386213 ;;
  *) exit 1 ;;
esac
version=v1.76.1
name="rclone-$version-osx-$arch"
mkdir -p "$target/cloud-tools" "$bundle/Helpers"
file="$target/cloud-tools/$name.zip"
if [[ ! -f "$file" ]]; then
  curl -fLsS --proto '=https' --proto-redir '=https' "https://downloads.rclone.org/$version/$name.zip" -o "$file.part"
  mv "$file.part" "$file"
fi
echo "$hash  $file" | shasum -a 256 -c -
unzip -p "$file" "$name/rclone" > "$bundle/Helpers/rclone"
chmod 755 "$bundle/Helpers/rclone"
codesign --verify --strict "$bundle/Helpers/rclone"
cp packaging/macos/RCLONE-LICENSE.txt "$bundle/Resources/"
