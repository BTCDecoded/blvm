#!/bin/sh
# RPM %postun. Reload systemd after the unit file is gone.
set -e
if [ -d /run/systemd/system ]; then
  systemctl daemon-reload >/dev/null 2>&1 || true
fi
exit 0
