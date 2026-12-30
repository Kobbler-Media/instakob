# instakob

The Kobbler installer. One command, then a setup page in your browser, and you have Kobbler and
Kobload working on your own computer: your library plus finding and downloading new things.
If you only want to serve media you already have, it can set up Kobbler on its own.

```sh
curl -fsSL https://raw.githubusercontent.com/Kobbler-Media/instakob/main/install.sh | sh
```

Needs Linux with Docker and Docker Compose. macOS and Windows aren't supported yet.

## What happens

1. The script checks Docker, then starts a small setup container and prints a one-time link.
   The page only opens on this computer. Add `--lan` to open it from another one, e.g. for a
   server with no screen: `curl … | sh -s -- --lan`.
2. The page walks you through:
   - your account;
   - where your movies, shows and books live;
   - the address you'll open Kobbler at;
   - faster video conversion on Intel, AMD or NVIDIA graphics;
   - for Kobload, if you want them: usenet and torrents without other apps, and a browser for
     sites with Cloudflare checks.

   Then it downloads Kobbler (about 2 GB the first time) and shows it starting up.
3. You land on a "Kobbler is ready" page with links to Kobbler, Kobload, the web player and the
   apps.

Everything lives in one folder, `~/kobbler` by default: `compose.yml`, `.env` with
generated secrets, `config/`, `engines/` if you picked any, and `instakob.json` with your answers.

## Changing, fixing or removing it

Run the same command again, or `~/kobbler/instakob`. It finds the existing install and opens
an overview:

- see what's running, and fix anything that isn't, using your saved settings;
- change any answer (your library is kept);
- remove Kobbler, keeping or deleting the library. Your media folders are never touched.

## Options

| Option | What it does |
|---|---|
| `--dir DIR` | Install folder (default: the existing install, else `~/kobbler`) |
| `--lan` | Let other computers open the setup page |
| `--port N` | Setup page port (default 8099) |
| `--image IMG` | Setup image (default `ghcr.io/kobbler-media/instakob:latest`) |
| `--keep` | Keep the setup page running after you finish |

## Status

**Done:** phase 1 of [docs/phasing.md](docs/phasing.md). That covers infra setup, launch,
the overview, repair and uninstall, all-in-one or Kobbler-only.

**Still to come:** app setup (TMDB, libraries, Discover, indexers, people), split installs
across two machines, macOS/Windows and GPU extras. Until app setup lands, the done page lists
the two things to set up in Kobbler by hand.

## Development

```sh
make            # fmt/clippy, svelte-check, shellcheck, tests, web build, image (tag :dev)
docker tag ghcr.io/kobbler-media/instakob:dev instakob:dev
INSTAKOB_IMAGE=instakob:dev ./install.sh --dir /tmp/kob-try --port 8199
cd web && INSTAKOB_API=http://localhost:8199 npx vite dev   # live-edit the wizard against it
```

Needs [koblibs](https://github.com/Kobbler-Media/koblibs) checked out next to this repo for
`@koblibs/ui`. The server tests include one that runs the real `docker compose config` over a
rendered install, so YAML and `.env` quoting mistakes fail in `make` rather than on someone's
first launch.

| Path | What |
|---|---|
| `install.sh` | Bootstrap: Docker checks, finds the install, runs the setup container. Also baked into the image and copied next to the install as `instakob` |
| `server/` | Rust (axum): token-gated API, host probes, folder checks, compose/.env rendering, launch runner, uninstall |
| `web/` | SvelteKit wizard on `@koblibs/ui` |
| `Dockerfile` | Wizard, server, docker CLI and compose plugin in one image |

## Design docs

| Doc | What's in it |
|---|---|
| [docs/architecture.md](docs/architecture.md) | Principles, bootstrap → setup container → compose, why a container, OS notes |
| [docs/wizard-steps.md](docs/wizard-steps.md) | Every step: inputs, defaults, what it writes, what skipping costs |
| [docs/topology-and-wiring.md](docs/topology-and-wiring.md) | Single vs split box, NATS/Meili placement, secrets, pairing code |
| [docs/rerun-and-repair.md](docs/rerun-and-repair.md) | State, idempotency, doctor checks, uninstall, upgrade, lost passwords |
| [docs/app-changes.md](docs/app-changes.md) | What kobbler, kobload, koblibs and CI need for the wizard to work |
| [docs/phasing.md](docs/phasing.md) | Build order and open decisions |

## Licence

AGPL-3.0-only, like the rest of Kobbler.
