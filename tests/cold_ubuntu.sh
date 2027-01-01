#!/bin/bash
# A disposable local image and trusted .deb are required. apt will download the SDK.
set -eu
package=$(realpath "${1:?Usage: bash tests/cold_ubuntu.sh FILE.deb SHA256}")
test -f "$package" && test "$(sha256sum "$package" | cut -d' ' -f1)" = "${2:?Use the recorded package SHA-256}"
docker run --rm --pull never -v "$package:/install/jaba.deb:ro" -e LANG=C.UTF-8 \
    -e DEBIAN_FRONTEND=noninteractive ubuntu:24.04 bash -ec '
if command -v clang-18 || command -v jaba; then exit 1; fi
t=$(date +%s)
apt-get -o Acquire::Retries=1 -o Acquire::http::Timeout=15 -o APT::Update::Error-Mode=any update
echo "Index seconds $(( $(date +%s)-t ))"
apt-get --no-install-recommends --no-remove -y install /install/jaba.deb
echo "Dependencies and install seconds $(( $(date +%s)-t ))"
mkdir "/tmp/ژبه زما"
chown 1000:1000 "/tmp/ژبه زما"
cd "/tmp/ژبه زما"
student() {
    setpriv --reuid 1000 --regid 1000 --clear-groups env -i PATH=/usr/bin:/bin LANG=C.UTF-8 HOME="$PWD" bash -ec "$1"
}
student "jaba --version; jaba halat --native; jaba naway salam; cd salam; jaba wagora --offline; jaba jor kra -o greeting; ./greeting; jaba wachalawa"
echo "Total seconds $(( $(date +%s)-t ))"
sha256sum salam/src/main.jaba >before
dpkg --purge jaba-dev-kit
test ! -e /usr/bin/jaba
dpkg -i /install/jaba.deb
student "cd salam; jaba wachalawa"
dpkg --purge jaba-dev-kit
test ! -e /usr/bin/jaba
sha256sum -c before
'
