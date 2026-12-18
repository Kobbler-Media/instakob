# Topology and wiring

## Roles

| Role | Runs | When |
|---|---|---|
| `all-in-one` (default) | kobbler api/web/db + kobload api/web/db + **one** NATS + Meili (+ optional download client, usenet engine, GPU services) | One box. The thing most people want |
| `kobbler` | kobbler api/web/db + NATS + Meili (+ GPU services) | Split, media server side |
| `kobload` | kobload api/web/db (+ download client, usenet engine, bitmagnet) | Split, acquisition side (e.g. a seedbox or a box with the VPN) |

Kobbler without kobload is also valid ("I just want to serve my own files"): the Kobload step
is skippable and the wanted/acquire UI then explains it's off.

## NATS

- **One NATS, owned by the kobbler side**, with JetStream and a token. Kobbler and kobload talk
  over it (`kobload_communication_mode = "nats"` is the default in
  `kobbler/api/src/routes/wanted/actions.rs`), so both must share it. Today each compose file
  starts its own NATS and `kobbler/docs/nats-deployment.md` asks the user to repoint one; the
  installer removes that choice.
- All-in-one: kobload's `NATS_URL` points at the shared service name, and port 4222 stays
  unpublished.
- Split: kobbler's box publishes 4222 on its LAN IP (`${NATS_BIND}:4222:4222`, not 0.0.0.0
  unless asked), and kobload's `NATS_URL=nats://<token>@<kobbler-lan-ip>:4222`.
- Token auth today, one shared token. A follow-up (see app-changes.md) is NATS accounts/users
  per service so kobload's credential can't impersonate kobbler. Not needed for v1.

## Meilisearch

Always on the kobbler box, never published. Only kobbler uses it. Master key generated, passed
via env (`MEILI_MASTER_KEY`); `kobbler.toml`'s `meili_url`/`meili_master_key` stay empty.
Confirm env wins over an empty toml value (app-changes.md).

## Secrets the installer generates

| Secret | Used by | Where |
|---|---|---|
| `NATS_TOKEN` | both | `.env` on both boxes |
| `MEILI_MASTER_KEY` | kobbler | kobbler `.env` |
| `POSTGRES_PASSWORD` ×2 | each app's db | its own `.env` (set before first boot: Postgres only reads it on init) |
| `KOBLOAD_API_KEY` | kobbler → kobload HTTP | kobload `.env`; set in kobbler via config API |
| kobbler ingest token | kobload → kobbler ingest URL | minted via kobbler's ingest-token API, written into kobbler's `kobload_ingest_url` |
| `USENET_CONTROL_KEY`, `USENET_STREAM_SECRET` | kobload api ↔ usenet engine | kobload `.env`, only if usenet engine picked |
| admin passwords | kobbler, kobload | the user types one; the installer sets both apps to it, or generates one and shows it once |
| installer token | wizard URL | memory only |

All generated with 32 random bytes and hex-encoded. The wizard ends with "Download a backup of
your keys" (encrypted zip, passphrase = admin password), because `.env` is otherwise the only
copy. That's the kob-deploy-secrets lesson, for everyone else.

## Split install: the pairing code

Order: **kobbler box first** (it owns NATS), then kobload.

1. On the kobbler box, the Kobload step offers "On another computer". The installer:
   - publishes NATS on the LAN IP,
   - mints the ingest token,
   - generates `KOBLOAD_API_KEY`,
   - shows a **pairing code**: a base64url blob `{nats_url, nats_token, kobbler_url, ingest_url, kobload_api_key, tag}`,
     plus a copy-paste one-liner for the other box:
     `curl -fsSL https://get.kobbler.dev | sh -s -- --role kobload --pair <code>`.
2. On the kobload box, the installer runs the Kobload-only wizard (indexers, download client,
   downloads folder), and its last step reports **back**: it asks for the kobbler box's wizard URL,
   or the user pastes kobload's URL into the kobbler wizard, which is waiting on a "Waiting for
   Kobload…" screen polling the URL typed or detected.
3. The kobbler installer sets `kobload_base_url` / `kobload_api_key` / ingest URL via kobbler's
   config API and runs kobbler's existing "test kobload connection" plus a NATS round-trip (an
   `api_info` / `nats/info` check on kobload, see app-changes.md).

The code holds secrets, so the wizard says so and it's single-use in spirit. Re-running the kobbler
side can issue a new one with rotated keys.

### Reachability rules the wizard enforces

- kobbler → kobload HTTP (`kobload_base_url`): a LAN URL, never `localhost`.
- kobload → kobbler ingest URL: a LAN URL.
- kobload → NATS: LAN IP:4222.
- usenet engine stream URL (`USENET_STREAM_BASE_URL`): must be reachable **from kobbler**. Bind
  on the LAN IP only (the compose comment already insists on this).
- The download client's completed folder must be mounted into kobload at `/downloads`, on
  kobload's box. Kobbler fetches finished files over HTTP, so no shared mount between boxes is
  needed.

Each rule gets a check in the wizard rather than a paragraph of docs.
