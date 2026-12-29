# Changes needed in the apps

What has to exist in kobbler, kobload, koblibs and CI before the wizard can drive a fresh install
without anyone touching a config file. Each item says whether it was **verified** against the
code on 2026-12-18 or still needs **confirming**.

## kobbler

| # | Change | Why | Status today |
|---|---|---|---|
| K1 | `ADMIN_PASSWORD` env for the first admin, replacing `DEV_ADMIN_PASSWORD` (dev env files switch to it) | Installer sets the user's chosen password; no log-grepping | **Done** (`api/src/admin_bootstrap.rs`; only a generated password is logged). Needs a release before the published image has it. Kobbler users have no display name, so no `ADMIN_NAME` |
| K2 | `kobbler admin reset-password <email>` CLI subcommand in the api image | Lost-password recovery from the installer | Verified missing: no admin CLI in `api/src/bin` |
| K3 | Installer API token: `KOBBLER_SETUP_TOKEN` env grants admin on API calls while set, or a bootstrap-minted admin API token | Installer configures without scraping a session cookie; the token is removed from `.env` when done | Confirm what token types `auth_tokens` supports |
| K4 | **Setup-status endpoint** `GET /api/v1/admin/setup/status`: counts per phase (files scanned/total, identified, discover rows ready, Meili indexing, kobload connected, GPU services reachable) | Step 12 progress + overview pills, without the installer knowing job internals | New |
| K5 | One-time login link (`POST …/auth/login-link` → URL valid ~5 min) | "Open Kobbler" lands signed in | New; check whether PIN-login code can be reused |
| K6 | Idempotent config writes: media roots upsert by path, ingest tokens by label | Re-runs converge instead of duplicating | Confirm current create semantics in `routes/admin/media_roots.rs` / `tokens.rs` |
| K7 | Env overrides for the infra keys (`MEILI_URL`, `MEILI_MASTER_KEY`, `NATS_URL`) must win over empty `kobbler.toml` values, and the Settings UI should show them read-only ("set by installer") | The installer owns infra; the Settings UI shouldn't let a user break NATS/Meili wiring by accident | Partly verified: `main.rs` reads "kobbler.toml, then MEILI_URL", so toml wins. Fine while the toml stays empty, but the read-only display is new |
| K8 | Watchlist bulk-add for the step-7 picks (or confirm the existing watchlist API takes a TMDB id without a library item) | Seeds For You rows on an empty library | Confirm |
| K10 | Local-path import from kobload when both share a filesystem (hardlink, fall back to copy) | Today kobload pushes each finished file to `POST /api/v1/admin/ingest/kobload`, so the library always gets a full copy. A torrent that keeps seeding doubles its disk use until kobload removes it, and the usual "one `/data` mount for downloads and media" layout can't help. Only matters all-in-one | Idea, not scheduled |
| K11 | kobbler web adapts when Kobload isn't set up or can't be reached: hide or disable want/request buttons and downloads views, and say why | A Kobbler-only install, or one whose Kobload is down, otherwise shows actions that can't work | Not yet confirmed what kobbler web does today |
| K12 | `disabled_sections` in `kobbler.toml`: sections off for everyone, read at startup | The "What do you want to use?" step writes it | **Done** (`crates/core/src/sections.rs`). Needs a release before the published image has it; an older image ignores the key and shows everything |
| K9 | `setup_completed` flag + kobbler web empty-state that says "Run the installer to finish setup" when key pieces are missing (no TMDB key, no roots) | Covers DIY installs that skipped steps | New |

## kobload

| # | Change | Why | Status |
|---|---|---|---|
| L1 | Same installer-token mechanism as K3 | Configure indexers/clients headlessly | `ADMIN_EMAIL`/`ADMIN_PASSWORD` env already exist (verified `api/src/main.rs`) |
| L2 | Reset-password CLI | Lost-password recovery | New |
| L3 | Health endpoint that reports NATS connected + the stream/consumer it needs | Split-install verification ("kobload is talking to kobbler's NATS") | `/api/v1/nats/info` exists (verified `routes/api_info.rs`); confirm it reflects a live connection |
| L4 | Download client test returns the client's completed-download path | Installer checks it maps under `/downloads` | `download-clients/test` exists (verified); confirm payload |
| L5 | Starter quality profile presets ("1080p", "4K", "smallest") | Step 10's one question | Confirm what `quality_profiles` seeds today |
| L6 | Indexer/client/debrid CRUD idempotency by name+url | Re-runs | APIs exist (verified `indexer-sources`, `download-clients`, `debrid/providers`, each with a test route); confirm upsert behaviour |
| L7 | Don't log a chosen `ADMIN_PASSWORD`; drop the `DEV_ADMIN_PASSWORD` fallback | The installer's password otherwise sits in the container log | **Done** (`api/src/startup.rs` returns only a generated password for logging) |
| L8 | kobload-web's nginx proxies to the hard-coded host `api:7080` | In a shared compose project `api` is kobbler's. instakob works around it with a `kobload` network where kobload-api is aliased `api`; an upstream env var would drop the workaround | New |

The kobload UI rewrite is a separate track. The wizard only needs these APIs, so it doesn't
wait on the redesign.

## koblibs

- Promote kobbler web's design tokens, type scale and shell pieces into `@koblibs/ui` so instakob's
  frontend shares them. That also helps the kobload redesign, which wants "the same treatment".

## Images / CI

| # | Change | Status |
|---|---|---|
| C1 | Publish the GPU service images (`tts-breeze`, `stt-parakeet-cpp`) to ghcr. `docker-compose.gpu.yml` builds them locally from source today | Verified: built locally (`image: kobbler-tts-breeze:latest` + `build:`); `release.yml` doesn't publish them |
| C2 | Publish `ghcr.io/kobbler-media/instakob` (amd64 + arm64) with release tags pinned to matching kobbler/kobload tags | New |
| C3 | Host `install.sh` / `install.ps1` at a stable URL (`get.kobbler.dev` or GitHub Pages / raw release asset) | New; domain TBD |
| C4 | CI job: run instakob headless (answers file) against a throwaway Docker-in-Docker, assert the doctor passes | Keeps the installer from rotting as the apps change |

## Compose templates

instakob renders its own per-role templates rather than reusing the repos' files, because those
carry `build:` sections with koblibs contexts and per-stack NATS. Consequences:

- Env var names stay identical to the repos' compose files so docs and `.env` knowledge carry
  over.
- A CI check diffs service env keys between the repos' compose and the instakob templates, so a
  new required env var in kobbler fails instakob's build instead of shipping a broken install.
