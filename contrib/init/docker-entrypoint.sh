#!/bin/sh
# Image entrypoint. HEALTHCHECK calls this with `health` so both use the same
# config and data directory. BLVM_CONFIG wins. Otherwise the image config at
# /etc/blvm/blvm.toml is used when it is present. BLVM_DATA_DIR defaults
# to /var/lib/blvm. Do not add a Docker VOLUME; the operator bind-mounts a
# directory owned by uid 61100.
set -eu
datadir="${BLVM_DATA_DIR:-/var/lib/blvm}"
config="${BLVM_CONFIG:-}"
if [ -z "$config" ] && [ -f /etc/blvm/blvm.toml ]; then
	config=/etc/blvm/blvm.toml
fi
if [ -n "$config" ]; then
	exec /usr/local/bin/blvm --config "$config" --data-dir "$datadir" "$@"
fi
exec /usr/local/bin/blvm --data-dir "$datadir" "$@"
