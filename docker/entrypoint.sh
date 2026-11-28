#!/bin/sh
set -eu
umask 077

mkdir -p "$GDPS_DATA_DIR/accounts/keys" "$GDPS_DATA_DIR/levels/deleted" "$GDPS_DATA_DIR/logs" /tmp/gdps-sessions
php /opt/gdps/init.php

php-fpm --fpm-config /opt/gdps/php-fpm.conf &
fpm=$!
nginx -e stderr -c /opt/gdps/nginx.conf -g 'daemon off;' &
nginx=$!

stop() {
    kill -QUIT "$nginx" "$fpm" 2>/dev/null || true
    wait "$nginx" "$fpm" 2>/dev/null || true
}
trap 'stop; exit 0' TERM INT
set +e
wait -n "$nginx" "$fpm"
status=$?
stop
test "$status" -ne 0 && exit "$status"
exit 1
