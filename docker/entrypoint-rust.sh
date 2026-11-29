#!/bin/sh
set -eu
umask 077

if [ "${GDPS_REQUIRE_MOUNT:-0}" = 1 ] &&
    ! awk -v directory="$GDPS_DATA_DIR" '$5 == directory { found = 1; exit } END { exit !found }' /proc/self/mountinfo
then
    echo "RustDash needs a persistent volume mounted at $GDPS_DATA_DIR" >&2
    exit 1
fi

# Railway mounts a new volume as root. Initialize its directory before dropping privileges.
if [ "$(id -u)" = 0 ]; then
    chown gdps:gdps "$GDPS_DATA_DIR"
    exec su -s /bin/sh -c 'exec /usr/local/bin/rustdash "$@"' gdps -- rustdash "$@"
fi

exec /usr/local/bin/rustdash "$@"
