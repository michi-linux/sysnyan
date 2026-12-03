#!/usr/bin/env bash
# Installs the built assets in fresh containers: test.sh <assets dir>
set -euo pipefail

assets=$(cd "$1" && pwd)
deb=$(basename "$assets"/sysnyan_*_amd64.deb)

for image in ubuntu:22.04 debian:12 ubuntu:24.04; do
  echo "== deb on $image"
  docker run --rm --name "sysnyan-rel-deb-${image//[:.]/-}-$$" -v "$assets:/assets:ro" -e DEB="$deb" "$image" sh -ec '
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -y -qq "/assets/$DEB" >/dev/null
    for b in sysnyan sysnyand sysnyan-helper; do
      if ldd "/usr/bin/$b" | grep "not found"; then echo "error: $b has missing libraries" >&2; exit 1; fi
    done
    grep -q "^Group=sudo$" /usr/lib/systemd/system/sysnyan-helper.service
    sysnyand --help | head -3
    apt-get remove -y -qq sysnyan >/dev/null
    test ! -e /usr/bin/sysnyand
  '
done

echo "== install.sh from the tarball, then --uninstall"
docker run --rm --name "sysnyan-rel-installsh-$$" -v "$assets:/assets:ro" ubuntu:22.04 sh -ec '
  mkdir /tmp/x
  tar -C /tmp/x -xzf /assets/sysnyan-*-x86_64.tar.gz
  /tmp/x/sysnyan-*-x86_64/install.sh | tee /tmp/install.log
  grep -q "systemd is not running" /tmp/install.log
  grep -q "^Group=sudo$" /usr/local/lib/systemd/system/sysnyan-helper.service
  grep -q "^ExecStart=/usr/local/bin/sysnyan-helper --group sudo$" /usr/local/lib/systemd/system/sysnyan-helper.service
  grep -q "^ExecStart=/usr/local/bin/sysnyand$" /usr/local/lib/systemd/user/sysnyand.service
  test -x /usr/local/bin/sysnyan
  /usr/local/bin/sysnyand --help | head -3
  mkdir -p /root/.local/share/sysnyan
  /tmp/x/sysnyan-*-x86_64/install.sh --uninstall | tee /tmp/uninstall.log
  grep -q "systemd is not running" /tmp/uninstall.log
  test ! -e /usr/local/bin/sysnyand
  test ! -e /usr/local/lib/systemd/system/sysnyan-helper.service
  test ! -e /usr/local/share/sysnyan
  test -d /root/.local/share/sysnyan
'
echo "all container tests passed"
