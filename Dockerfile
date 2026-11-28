FROM php:8.3.37-fpm-alpine3.24@sha256:1180fcd9c96923142c08b3bb6b7fac865dbf3c802fc9f42982e5323aedee97a8 AS php-src
RUN set -eu; \
    mkdir -p /runtime /pdo; \
    tar -xJf /usr/src/php.tar.xz -C /pdo --strip-components=3 --wildcards 'php-*/ext/pdo_mysql/*'; \
    extension_dir="$(php -r 'echo ini_get("extension_dir");')"; \
    for file in /usr/local/bin/php /usr/local/sbin/php-fpm "$extension_dir/opcache.so"; do \
        ldd "$file" 2>/dev/null | awk '/=> \/(usr\/)?lib\// {print $3}' | sort -u | while read -r lib; do \
            cp -L --parents "$lib" /runtime; \
        done; \
        cp --parents "$file" /runtime; \
    done

FROM nginx:1.28-alpine-slim AS nginx-src

FROM frolvlad/alpine-gxx@sha256:3463a8c9b38ceef975b4107d7300d0c23311651a8c5177e89d5d8883e405135d AS build
COPY --from=php-src /usr/local/include/php /usr/local/include/php
COPY --from=php-src /pdo /pdo
COPY --from=php-src /runtime /runtime
COPY --from=nginx-src /usr/sbin/nginx /runtime/usr/sbin/nginx
COPY --from=nginx-src /usr/lib/libpcre2-8.so.0 /runtime/usr/lib/libpcre2-8.so.0
ADD --checksum=sha256:f90afc8b245365df2d1cbe3625e4820c6ed47296940fc8fdba1f10a39093181c https://codeload.github.com/krakjoe/apcu/tar.gz/819fce90c469a5666b1706036cd66120af419f1f /apcu.tar.gz
RUN set -eu; \
    mkdir /apcu; \
    tar -xzf /apcu.tar.gz -C /apcu --strip-components=1; \
    php_includes="-I/usr/local/include/php -I/usr/local/include/php/main -I/usr/local/include/php/TSRM -I/usr/local/include/php/Zend -I/usr/local/include/php/ext"; \
    extensions="$(find /runtime/usr/local/lib/php/extensions -name opcache.so)"; \
    extensions="$(dirname "$extensions")"; \
    gcc -shared -fPIC -O2 -D_GNU_SOURCE -DCOMPILE_DL_PDO_MYSQL -DPDO_USE_MYSQLND \
        $php_includes /pdo/pdo_mysql.c /pdo/mysql_driver.c /pdo/mysql_statement.c -o "$extensions/pdo_mysql.so"; \
    gcc -shared -fPIC -O2 -pthread -D_GNU_SOURCE -DCOMPILE_DL_APCU -DHAVE_APCU=1 \
        -DAPC_MMAP=1 -DAPC_NATIVE_RWLOCK=1 -DAPC_HAS_PTHREAD_MUTEX=1 -DHAVE_SIGACTION=1 \
        $php_includes /apcu/apc*.c /apcu/php_apc.c -o "$extensions/apcu.so"; \
    strip --strip-unneeded /runtime/usr/local/bin/php /runtime/usr/local/sbin/php-fpm /runtime/usr/sbin/nginx "$extensions"/*.so

FROM alpine:3.24
COPY --from=build /runtime /
COPY --from=php-src /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
RUN addgroup -g 10001 gdps && adduser -D -H -u 10001 -G gdps gdps \
    && mkdir -p /srv/gdps /data && chown gdps:gdps /data
COPY server/ /srv/gdps/
COPY docker/nginx.conf docker/php-fpm.conf docker/init.php docker/operator.php docker/request.php docker/entrypoint.sh /opt/gdps/
COPY docker/php.ini /usr/local/etc/php/php.ini
RUN rm -rf /srv/gdps/data /srv/gdps/tools/logs \
    && ln -s /data /srv/gdps/data \
    && ln -s /data/logs /srv/gdps/tools/logs \
    && chmod -R a+rX /srv/gdps /opt/gdps /usr/local/etc/php \
    && chmod +x /opt/gdps/entrypoint.sh \
    && php -d apc.enable_cli=1 -r 'exit(count(array_diff(["sqlite", "mysql"], PDO::getAvailableDrivers())) || !extension_loaded("Zend OPcache") || !apcu_store("probe", 1) || apcu_fetch("probe") !== 1);'

ENV GDPS_DATA_DIR=/data GDPS_WORKERS=4
USER 10001:10001
WORKDIR /srv/gdps
EXPOSE 8080
STOPSIGNAL SIGTERM
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --start-interval=1s \
  CMD wget -Y off -q -T 2 -O /dev/null http://127.0.0.1:8080/healthz || exit 1
ENTRYPOINT ["/opt/gdps/entrypoint.sh"]
