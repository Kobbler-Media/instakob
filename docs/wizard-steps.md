# Wizard steps

Each step lists what it asks, its default, what it does, how it's verified, and what skipping costs.
On a re-run every step opens pre-filled from the **live apps** (see rerun-and-repair.md) and shows
a status pill: ✓ working / ⚠ needs attention / — skipped.

Steps 0–4 are infra (the installer owns them). Steps 5–12 are app setup, done through kobbler's
and kobload's APIs once they're healthy. Infra comes first so the app steps can test things
live.

---

## 0. Welcome & host check (automatic)

Shows: Docker version, compose version, CPU/RAM/free disk in the install dir, LAN IP, GPUs
(NVIDIA via `--gpus all nvidia-smi` in a throwaway container; Intel/AMD via `/dev/dri`), and
port collisions on 5173/6766/6767/5174/7080/4222.

- Blocks only on: no Docker, compose v2 missing, < 2 GB free RAM, < 10 GB free disk.
- Port collisions → offers the next free port; written to `.env`.
- Existing install detected → jumps to the **overview** (rerun-and-repair.md) instead.

## 1. What are we setting up?

Three cards:

1. **Everything on this computer** (default): all-in-one.
2. **Media server here, downloads on another computer**: kobbler role now, pairing code later.
3. **Just the downloads part (I have a pairing code)**: kobload role. Usually reached via
   `--pair`, which pre-selects this.

Plus a text link: "I only want to serve my own files". Kobbler only; the Kobload steps get
skipped with an explanation.

## 2. Your account

- Name, email (used as login), password ×2. The default email is `admin@localhost` if the user
  doesn't want to give one.
- The same credentials go to kobbler and kobload (kobload has `ADMIN_EMAIL`/`ADMIN_PASSWORD`
  env; kobbler needs the equivalent, see app-changes.md).
- No grepping logs. "Generate one for me" shows the password once with a copy button.

### What do you want to use? (built, between 2 and 3)

Seven cards, any number of them: Movies, TV shows, Sports, Live TV, IPTV, Audiobooks, Books. Movies
and TV start ticked on a new install. What isn't picked goes to `disabled_sections` in
`config/kobbler.toml`, which takes it out of Kobbler's menus, Home, search, settings and jobs for
everyone. Kobbler → Settings → Sections changes it later.

- The choice isn't kept in `instakob.json`. A re-run reads it from `kobbler.toml`, writes it only
  when it was changed in the wizard, and then restarts the api.
- The media step asks about, and makes folders for, only what was picked. On a re-run, folders of
  something switched off stay mounted, so turning it back on finds the library again.
- Later steps should go by the same answer: no Hardcover or Kobo questions without books, no
  usenet or indexers for someone who only wants Live TV.

## 3. Where your media lives

Per library type picked (Movies, TV, Sports, Books, Audiobooks), any of which can be "I don't have any yet":

- Host folder path (typed, or browsed under `$HOME`), checked from a throwaway container. The
  check runs as the uid the api container uses, so permission problems surface here rather
  than as an empty library later.
- Read-only toggle. Default is read-write, because kobload imports and sidecar/artwork writes
  need it; it explains what read-only disables.
- "Where should new downloads go?" picks the **default root** per type (`media_roots.is_default`).
  If the user has no folders, the installer creates `<install-dir>/media/<kind>` for each kind picked.

Writes: one `- <host>:/media/<name>` mount per folder in compose. Media roots are created in
step 6, once kobbler is up.

Skip cost: "Nothing will show in your library until you add a folder or download something."

## 4. Extras to install (infra choices, all optional)

Shown as cards, each with "what you get" and "what happens without it":

| Option | Adds | Without it |
|---|---|---|
| **Hardware video transcoding** | `/dev/dri` device or NVIDIA reservation on the api | Software transcoding: fine for direct play, CPU-heavy for 4K → phone |
| **Smart features (GPU)**: skip intro/credits, transcripts, generated subtitles, read-aloud, semantic search | `compose.gpu.yml` services, chosen individually: `embed-vision` (skip detect + search), `embed-text`, `stt-parakeet-cpp`, `tts-breeze` | No Skip Intro/Credits buttons, no audiobook transcripts or generated subtitles, no text-to-speech, keyword-only search. Everything else works |
| **Download client** (all-in-one / kobload role) | A bundled Transmission container sharing the downloads folder with kobload | Bring your own (step 9) or use debrid/usenet only |
| **Usenet without SABnzbd** (built, with Kobload) | `kobload-usenet` + its keys | Usenet needs SABnzbd, or isn't used |
| **Torrents without a debrid service** (built, with Kobload) | `kobload-torrent` + its keys. The VPN is added in Kobload afterwards | Torrents need Transmission or a debrid service |
| **Get past browser checks** (built, with Kobload) | `byparr`, `byparr-updater` (Watchtower, nightly, scoped to those two), and `SOLVER_URL` on kobload's api | Sites behind a Cloudflare check, such as 1337x, can't be searched |

The engines publish no ports: Kobbler fetches streams over the compose network. They run as the
owner of the install folder and keep their state in `<dir>/engines`.

**Address** (built): how people open Kobbler. The default is this computer's LAN address
(`http://<ip>:<web port>`). "My own web address" takes an `http(s)://` URL the user already
serves (Tailscale `serve`, their own domain behind Caddy/NPM/Traefik with a DNS-challenge cert,
Cloudflare Tunnel). The help text names those and says what to point them at. Setup writes the
choice to kobbler's `public_url` in `config/kobbler.toml` (only that key, through toml_edit,
restarting the api on a re-run when it changed) and uses it for every link it shows. It
doesn't run a proxy or issue certificates. The WASM player is the one part that can be pickier
without https.

Details:
- The GPU card is only enabled when step 0 found an NVIDIA GPU and the container toolkit. Without
  them it's greyed out with the reason and a link. Open question in phasing.md: a CPU-only
  `embed-vision` (llama.cpp CPU image) so skip detection works slowly without a GPU.
- `tts-breeze` shows the model licence (Breeze-TTS-2 weights are research/non-commercial) and
  needs an explicit tick.
- Model downloads are large. The card shows sizes, and they're pulled in the background during
  step 12, not blocking.
- koblem is **not** offered: its README says it's not installable as-is. Settings → advanced can
  still take an existing koblem URL later.

### → Launch (automatic, between 4 and 5)

Render `compose.yml` + `.env`, `docker compose pull` with a per-image progress bar,
`up -d`, then wait for health checks (api `/health`, Meili `/health`, Postgres). Failures show
the failing container's last 50 log lines and a "Copy diagnostics" button. Nothing after this
point needs a restart of the stack, except step 4 changes on re-run.

---

## 5. Metadata keys

- **TMDB API Read Access Token**: strongly recommended. A guided "get one" panel with
  screenshots of TMDB's settings page, and the token is validated with a live request.
  Skip cost: "Movies and TV won't get posters, details or Discover rows. Your files still play."
- **Hardcover** (books, optional), **TVDB** (optional): same pattern, collapsed under "More
  sources".
- Writes via kobbler's video/book metadata provider config APIs (the TMDB provider declares
  `api_key` in `video_metadata/tmdb.rs`).

## 6. Libraries in kobbler

Automatic from step 3: create each media root through the media-roots API, set defaults, turn on
the file watcher, and enqueue the first scan, which step 12 shows. Idempotent: matched by
container path, so a re-run updates rather than duplicates.

## 7. Region & Discover

- Region (pre-filled from the browser locale) → `discover_region`.
- Language of the titles on Home and in Discover (also from the browser locale, with "Any language")
  → `discover_language`, which is English until it is set.
- "Which streaming services do you have?" as a logo grid → `discover_streaming_services`. It drives
  the "On your services" rows and tells people when they don't need to download at all.
- **"Pick a few things you like"**: a poster wall of TMDB trending/popular. The picks go to the
  admin's watchlist and seed For You and Because-you-liked rows, so the home page isn't empty
  even with no library yet. Skippable, and needs TMDB (hidden if step 5 was skipped).
- Kicks off `discover_sync` (step 12 tracks it).

## 8. Getting new things: Kobload (skipped if "serve my own files")

- All-in-one: nothing to ask. The installer already started kobload; this step wires it: sets
  `kobload_base_url` (service URL), `kobload_api_key`, mints an ingest token and sets
  `kobload_ingest_url`, `kobload_communication_mode = nats`, then runs kobbler's
  `POST /api/v1/admin/test-kobload` plus a NATS round-trip.
- Kobbler role: shows the pairing code + one-liner (topology-and-wiring.md) and a "Waiting for
  Kobload…" panel. The user can go on and come back; the overview flags it until paired.
- Kobload role: this is the start of the kobload wizard (steps 9–10, then report back).

## 9. Where to find things: indexers (kobload)

Neutral list, no defaults pre-ticked. Kobload ships no credentials and this step doesn't change
that.

- **I use Prowlarr** → URL + API key → `indexer-sources/sync-prowlarr`.
- **Add an indexer directly**: Newznab/Torznab URL + key, or a Cardigann definition from the
  definitions list, with per-definition fields rendered from the definition.
- **Debrid service** (Real-Debrid, AllDebrid, Premiumize, TorBox) → `debrid/providers` + test.
  For most newcomers it's the fastest route to "press play and it streams", so the card says
  that plainly.
- Each added source runs `indexer-sources/{id}/check` (or `test-indexer`) and shows ✓/✗ inline.

Skip cost: "Search and Want won't find anything until you add a source. Your library still works."

## 10. How things get downloaded: download client (kobload)

- **Bundled Transmission** (if picked in step 4): already running, auto-registered via
  `download-clients` with the shared `/downloads` path. Nothing to ask.
- **Existing Transmission / SABnzbd** → URL, credentials, plus "where does it save finished
  downloads?" as a host path, mounted into kobload at `/downloads`. The installer checks that the
  client's reported completed dir maps under that mount, the classic "downloads but never
  imports" failure.
- **Usenet engine** (if picked) → provider host/port/SSL/user/pass/connections, tested.
- **Debrid only** → nothing extra.
- Quality defaults: one question, "Prefer 1080p / 4K / smallest", mapped to a starter quality
  profile + `upgrade-defaults`. Everything else stays at defaults.

Skip cost: "Downloads can be found but not fetched; streaming via debrid still works if set."

## 11. People

- Add household members: name, email or just a username, role (admin/contributor/viewer, mapped to
  kobbler's roles), optional per-user password or "they'll set it with a PIN on first login".
- Optional: Kobo e-reader per user (shows the sync URL step later).
- Uses kobbler's users API. Idempotent by email/username.

## 12. Getting things ready (progress)

A full-screen progress view in kobbler's style. Rows, each with a bar or spinner and a plain
line of status:

| Row | Source |
|---|---|
| Scanning your folders (n of m files) | media_root_scan jobs |
| Matching titles & fetching artwork | identify/metadata jobs |
| Building Discover rows | discover_sync |
| Search index | Meili indexing tasks |
| Smart-feature models downloading (if picked) | GPU containers' health/start_period |
| Kobload connected | test-kobload + NATS round trip |

- Backed by **one aggregate setup-status endpoint** in kobbler (app-changes.md) rather than the
  wizard knowing every job type.
- "Continue" turns on once Discover rows exist **or** the first scan has produced ≥ 1 item: the
  "there's content when I land" bar. Long tails (thumbnails, loudness, skip detection) keep
  running in the background, and the screen says so.

## 13. Done: your apps

- **Open Kobbler** (big button) → the web UI, already signed in via a one-time login link
  (app-changes.md), not a second password prompt.
- **Watch in a browser**: `http://<lan-ip>:5173/player/` (the wasm player).
- **Android phone & Android TV / Google TV**: kobapp release download + QR code; "pair with a
  PIN from your profile page". Mention auto-updates via kobup.
- **Linux desktop**: kobapp release.
- **Kobo e-reader**: sync URL per user + the one-line `Kobo eReader.conf` instruction.
- **iPhone / iPad**: "Needs love." The port exists (VLCKit 4 via kobvlc) but there's no build
  on the App Store or TestFlight yet. Use the browser player meanwhile.
- **Outside your home**: a short callout linking `kobbler/docs/deployment-reverse-proxy.md`.
  Remote access isn't part of v1.
- "Save your keys" backup download (topology-and-wiring.md) and "Run this again any time: `~/kobbler/instakob`".
