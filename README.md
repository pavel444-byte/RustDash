# RustDash

RustDash is a Geometry Dash private server with a Rust backend, SQLite storage, and a Geode client mod. It uses the game protocol and storage schema from [Cvolton/GMDprivateServer](https://github.com/Cvolton/GMDprivateServer). The default Docker image runs one server process and needs one volume.

## Run with Docker

```sh
docker compose up --build -d --wait
curl -f http://127.0.0.1:8080/healthz
```

Open `http://127.0.0.1:8080/` for the server page. The game API is `http://127.0.0.1:8080/database`. The named volume `gdps-data` holds accounts, level uploads, cloud saves, and any legacy data. Compose keeps it across restarts, image upgrades, and `docker compose down`. Keep the same Compose project name and avoid `docker compose down --volumes`.

For a weekend or small private server, use the [free Railway deployment](docs/hosting.md#railway-free). For an existing Dokploy machine, follow the [Dokploy deployment](docs/hosting.md#dokploy).

### Connect with Geode

1. Install [Geode 6.0.0](https://github.com/geode-sdk/geode/releases/tag/v6.0.0) for Geometry Dash **2.2091** and the [RustDash 1.3.0 package](dist/rustdash.geode). The package contains Windows x64 and Android 32/64-bit builds.
2. Open **GDPS** on the main menu. The RustDash address is prefilled and appears in the saved list. Use **Paste** and **Add** to save another address. **Edit** lets you rename, change an address, or remove a saved entry.
3. Choose **Join** and confirm the restart. You can also join from **Hub** on the main menu. Create an account or sign in for that server. Each address gets separate local saves.
4. Use **Log Out** in the manager or **Log Out of GDPS** in the mod settings to restart on the official server. You can rejoin the saved server and continue with the same private profile.

The mod accepts HTTPS and local HTTP addresses. Server selection is local to your installation. Adding your server to the public directory requires listing it through [GDPS Hub](https://www.gdpshub.com/).

Each private profile keeps its local account, progress, created levels, and save backups in `RustDash/<server-id>/` inside the Geometry Dash save directory. On the first launch with a private profile selected, RustDash imports that server's prefixed saves from earlier versions and leaves the original files available as backups. Logging out switches back to Geometry Dash's standard save files.

### Configuration

| Setting | Default | Purpose |
| --- | --- | --- |
| `GDPS_BIND` | `127.0.0.1` | Host interface for Docker Compose. Use `0.0.0.0` to make the service available on your LAN. |
| `GDPS_PORT` | `8080` | Host port for Docker Compose. |
| `GDPS_PUBLIC_URL` | Request origin | Canonical game API URL, including `/database`, for cloud saves. Set this behind an HTTPS proxy. |
| `GDPS_TRUSTED_PROXY` | Empty | Exact proxy IP accepted as a source of `X-Real-IP`. |
| `GDPS_WORKERS` | `4` | SQLite connections and maximum concurrent database operations. |
| `GDPS_AUTH_CACHE` | `1` | Cache successful credential checks in bounded memory. Set `0` to disable. |
| `GDPS_REQUIRE_MOUNT` | Compose enables it | Refuse to start when the data directory lacks a mounted volume. Set to `1` for an individual container you deploy with persistent storage. |

The binary also accepts `PORT`, `GDPS_LISTEN`, and `GDPS_DATA_DIR` when run directly. Use `cargo run --locked` with Rust 1.96+ for a local development server. The default data directory outside Docker is `./data`.

Run operator commands inside the service container.

```sh
docker compose exec gdps rustdash admin YourUsername
docker compose exec gdps rustdash schedule daily 42 "$(date +%s)"
```

### Compatibility

The native server handles registration and GJP/GJP2 authentication, backup and sync, profiles and leaderboards, level publishing and browsing, level leaderboards, ratings, comments, votes, lists, maps, gauntlets, timely levels, quests, chests, legacy direct messages, friends, blocks, follows, and reports. For 2.2091 it supports registration sessions, timed content status, and the newer level response fields. Group messaging threads, editor sound packs, and death-data services are outside the current implementation. The notifications endpoint returns an empty list.

Cvolton remains available for its PHP dashboard, tools, music integrations, and other original features. Run it alongside Rust for endpoints handled only by PHP.

```sh
docker compose -f compose.yaml -f compose.compat.yaml up --build -d --wait
```

Use `GDPS_OPERATOR_PASSWORD` to enable protected PHP tools. For all requests to use the original PHP implementation, run `docker compose -f compose.legacy.yaml up --build -d --wait`. Both configurations use the same volume as Rust if the Compose project name stays the same. The Rust server reads existing version-1 SQLite databases and opens legacy file-backed levels and plaintext saves. Keep a backup before an upgrade. Sites using the upstream encrypted-save option should verify and migrate those saves through PHP before switching to native requests.

If your existing deployment uses MariaDB, keep the PHP container and database volume.

```sh
GDPS_DB_PASSWORD='choose-a-password' GDPS_PORT=8081 docker compose \
  -p rustdash-mariadb -f compose.yaml -f compose.mariadb.yaml up --build -d --wait
```

### Verify

Run against a disposable test instance. The smoke test creates accounts, levels, and social activity. The restart option checks that the uploaded level and cloud save survive.

```sh
python3 scripts/smoke.py --modern --restart
```

`scripts/bench.py` measures the recent-level endpoint with HTTP keep-alive. For mod builds on other platforms, use [the Geode workflow](https://github.com/pavel444-byte/RustDash/actions/workflows/geode.yml), or install the [Geode SDK](https://github.com/geode-sdk/geode/releases/tag/v6.0.0) and [Geode CLI](https://github.com/geode-sdk/cli/releases/tag/v4.0.2) and run `geode build --config Release` from `mod/`.

In the Linux amd64 Docker test, the Rust runtime image was about 13.2 MB uncompressed. The previous PHP runtime image was 73.7 MB. With about 5,000 synthetic levels, the Rust process used about 5 MiB of proportional resident memory after the list benchmark. These measurements exclude the build toolchain and level data from the image size.

The server schema and upstream PHP fork start from [Cvolton revision 56665db](https://github.com/Cvolton/GMDprivateServer/tree/56665db25ed286d6f4204a70bf5b62c124ce8473) and retain the [GPLv3 license](server/license.md) and [credits](server/README.md). The original Geode mod code uses the repository's [MIT license](LICENSE).
