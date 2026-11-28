# RustDash

A Geometry Dash private server based on [Cvolton/GMDprivateServer](https://github.com/Cvolton/GMDprivateServer). The server uses PHP and the Geode mod uses C++23. The default Docker deployment runs Nginx, on-demand PHP-FPM, and SQLite in one container.

## Start the server

Start the server with Docker Engine 25+ and the Compose plugin.

```sh
docker compose up --build -d --wait
```

The dashboard is at `http://127.0.0.1:8080/dashboard/`, registration is at `/tools/account/registerAccount.php`, and the game API is at `http://127.0.0.1:8080/database`. The health endpoint checks the database and the level endpoint checks the game protocol.

```sh
curl -f http://127.0.0.1:8080/healthz
curl -fsS -d 'gameVersion=22&type=4&page=0' http://127.0.0.1:8080/database/getGJLevels21.php
```

The named volume `gdps-data` holds the database, level files, cloud saves, and tool logs. Back up the volume with the service stopped. `docker compose down` keeps it.

### Connect from Geode

1. Install Geode **6.0.0** for Geometry Dash **2.2091**. Install the [Geode package for Windows x64 and Android 32/64-bit](dist/rustdash.geode). For other platforms, build from `mod/` or use a successful platform artifact from [GitHub Actions](https://github.com/pavel444-byte/RustDash/actions/workflows/geode.yml).
2. In the mod settings, enter the game's API base URL and restart Geometry Dash. Use `http://127.0.0.1:8080/database` when the client and Docker run on the same device. For a different device on your network, enter the Docker host's private IP address.
3. Register a GDPS account from the mod's **GDPS** menu or from the dashboard, then log in in-game. An empty **Server URL** returns to the official server after a restart. Each normalized server URL selects its own local save filenames.

The mod implements its own server selection and request routing, inspired by [GDPS Hub](https://github.com/Kingminer7/GDPS-Hub). It switches the active account and save profile at startup. It requires no Server API or image-rendering mod dependencies.

### Configuration

Compose reads settings from the shell or a local `.env` file.

| Setting | Default | Purpose |
| --- | --- | --- |
| `GDPS_BIND` | `127.0.0.1` | Host address to publish. Set `0.0.0.0` for LAN access. |
| `GDPS_PORT` | `8080` | Host port. |
| `GDPS_PUBLIC_URL` | Request origin | Canonical game API base URL, including `/database`, for cloud saves behind a proxy. |
| `GDPS_TRUSTED_PROXY` | Empty | Exact proxy IP as seen by the container. Requests from that address may supply `X-Real-IP`. |
| `GDPS_WORKERS` | `4` | Maximum PHP-FPM children. Idle workers exit after 15 seconds. |
| `GDPS_AUTH_CACHE` | `1` | Cache successful credential checks in bounded shared memory. Use `0` to disable it. |
| `GDPS_OPERATOR_PASSWORD` | Empty | Enable HTTP Basic access to maintenance, account linking, and remote level or song import/export tools. |
| `GDPS_DISCORD_ENABLED` | `0` | Enable optional Discord integration with `GDPS_DISCORD_SECRET` and `GDPS_DISCORD_BOT_TOKEN`. |

For a public server, terminate HTTPS at a reverse proxy, preserve the incoming Host header, and forward the client address as `X-Real-IP`. Set `GDPS_PUBLIC_URL=https://your-host.example/database`. The mod accepts HTTPS and local HTTP addresses.

SQLite starts with three daily quests. An operator can grant administrator permissions or schedule levels using the Docker CLI.

```sh
docker compose exec gdps php /opt/gdps/operator.php admin YourUsername
docker compose exec gdps php /opt/gdps/operator.php schedule event 42 '2026-12-01 00:00 UTC'
```

Run upstream maintenance on demand with `docker compose exec gdps php /srv/gdps/tools/cron/cron.php`. Cvolton's maintenance includes an automatic leaderboard ban pass and cleanup.

### MariaDB mode

Use a separate Compose project for MariaDB so its level files and cloud saves have their own volume.

```sh
GDPS_DB_PASSWORD='choose-a-password' GDPS_PORT=8081 docker compose \
  -p rustdash-mariadb -f compose.yaml -f compose.mariadb.yaml up --build -d --wait
```

The MariaDB volume initializes from the upstream `server/database.sql`. For existing Cvolton data, apply any relevant upstream migrations in `server/_updates/`, then use `GDPS_DB_DRIVER=mysql`, `GDPS_DB_HOST`, `GDPS_DB_PORT`, `GDPS_DB_NAME`, `GDPS_DB_USER`, and `GDPS_DB_PASSWORD` on the app container. Mount the existing level and account data at `/data`, writable by UID 10001. SQLite and MariaDB use separate database files and have no automatic data conversion.

## Coverage

The fork retains Cvolton's legacy and 2.2 protocol routes, including account and GJP/GJP2 authentication, level publishing and downloading, searches, lists, map packs, gauntlets, daily/weekly/event schedules, ratings, comments, voting, reports, profiles, leaderboards, friends, blocks, messages, backup/sync, chests, quests, custom songs, dashboard, moderation and maintenance tools. Upstream integrations that fetch third-party content depend on those services. Configure roles, content, and integrations for the features you want to use.

`scripts/smoke.py` exercises the main flows over HTTP on a fresh instance. It creates sample accounts, a level, and social activity. `scripts/bench.py` measures the recent-level endpoint using HTTP keep-alive.

## Measured resource use

On the Linux amd64 test host, the SQLite runtime image measured **73.7 MB** uncompressed. Running the same app image with MariaDB added a **330.1 MB** database image. With roughly 5,000 synthetic level rows, the SQLite data directory used about **1.6 MiB**, and the MariaDB database directory used about **178 MiB**. These figures exclude Docker build caches. The fixture includes synthetic metadata and small smoke-test payloads.

The running SQLite app used about **24 MiB** of proportional resident memory after startup. With MariaDB, the app used about **23 MiB** and the database process added about **128 MiB**. In two 1,000-request, single-client runs against the recent-level endpoint, median latency was **1.3–2.1 ms** on SQLite and **5.3–6.3 ms** on MariaDB. Both modes used the same synthetic data and HTTP keep-alive. A separate 440-request run used about **0.59 CPU-seconds** in the SQLite server processes and **2.22 CPU-seconds** across the MariaDB stack. Concurrency, write volume, and hardware affect these results.

## Build the mod

Install [Geode CLI](https://github.com/geode-sdk/cli/releases/tag/v4.0.2), the [Geode 6.0.0 SDK and binaries](https://github.com/geode-sdk/geode/releases/tag/v6.0.0), and the target platform's C++ toolchain. From `mod/`, run `geode build --config Release`. The GitHub workflow specifies the SDK, bindings revision, and build targets.

The server fork in `server/` starts from [Cvolton revision 56665db](https://github.com/Cvolton/GMDprivateServer/tree/56665db25ed286d6f4204a70bf5b62c124ce8473) and retains [upstream's GPLv3 license](server/license.md) and [credits](server/README.md). The mod and original project code use the repository's [MIT license](LICENSE).
