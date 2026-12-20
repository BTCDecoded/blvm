#!/bin/sh
# RPM %post. $1 is 1 on first install and 2 on upgrade.
set -e
if command -v systemd-sysusers >/dev/null 2>&1; then
  systemd-sysusers blvm.conf >/dev/null 2>&1 || \
    systemd-sysusers /usr/lib/sysusers.d/blvm.conf >/dev/null 2>&1 || true
fi
if [ ! -e /etc/blvm/blvm.toml ] && [ -f /usr/share/doc/blvm/blvm.toml.example ]; then
  mkdir -p /etc/blvm
  cp /usr/share/doc/blvm/blvm.toml.example /etc/blvm/blvm.toml
  chmod 640 /etc/blvm/blvm.toml
  if getent group blvm >/dev/null 2>&1; then
    chown root:blvm /etc/blvm/blvm.toml || true
  fi
fi
if [ -d /run/systemd/system ]; then
  systemctl daemon-reload >/dev/null 2>&1 || true
fi
exit 0
