# Architecture

## Principles

- **The apps are the source of truth.** The installer owns infra (compose, `.env`, secrets);
  everything an app has a settings page for is set through that app's API and read back from it on
  re-run. No second copy of app config that can drift.
- **Every step is skippable unless the stack can't boot without it**, and each skip says in one
  line what won't work (e.g. "No TMDB key: movies and shows won't get posters or details, and
  Discover stays empty").
- **Every step is idempotent.** Re-running a step converges on the answer; it never duplicates a
  media root, token or indexer.
- **Verify before moving on.** Each step ends with a live check (test connection, folder visible
  inside the container, key accepted) rather than trusting input.
- **Nothing reaches the internet that the user didn't pick.** Indexers, debrid, PIN relay, TMDB are
  all explicit choices; the installer ships no indexer credentials or defaults (kobload's
  lawful-use stance applies).

## Three pieces

1. **Bootstrap script** (`install.sh`, `install.ps1`): small and readable, since people pipe it
   to a shell. Its jobs:
   - Check that `docker` and `docker compose` exist and the daemon answers. If not, print the
     per-OS install link (Docker Engine on Linux, Docker Desktop on macOS/Windows) and stop. Don't
     auto-install Docker: it needs root or a GUI installer and differs per distro.
   - Check that the user can reach the daemon (the `docker` group or rootless). Explain if not.
   - Pick the install dir: `~/kobbler` by default, or the one found from a previous run (see
     rerun-and-repair.md).
   - `docker run` the installer container (below), stream its log, and print the wizard URL.
   - Write `<install-dir>/instakob` (and `instakob.ps1`) so a re-run doesn't need the curl line.
2. **Installer container** `ghcr.io/kobbler-media/instakob:<tag>`: a Rust (axum) server plus a
   static SvelteKit build. It carries the docker CLI and the compose plugin and drives the
   **host** daemon through the mounted socket. It's short-lived: it exits when the wizard
   finishes, unless started with `--keep`.
3. **The stack itself**: plain compose projects in the install dir that keep working with
   `docker compose` and no installer, so the install isn't locked in.

## Why a container, not a host binary

A container can launch containers: with `/var/run/docker.sock` mounted it creates **sibling**
containers on the host daemon, not nested ones. That gives:

- one artifact for Linux, macOS and Windows: Docker Desktop exposes the same socket path to
  containers on all three;
- no per-OS binaries to sign or notarise (macOS Gatekeeper and Windows SmartScreen would both
  fight a downloaded binary);
- the same image pinned to the same kobbler/kobload release tags, so installer and stack move
  together.

The trade-offs, and how to handle them:

| Gotcha | Handling |
|---|---|
| Bind-mount paths in compose are resolved by the **host** daemon, not inside the installer | Mount the install dir at the **same absolute path** inside the installer (`-v "$DIR:$DIR"`) and always write absolute host paths into compose |
| The installer can't see arbitrary host folders, e.g. to browse to the media library | Folder picker = text box + "check" that runs `docker run --rm -v <path>:/p:ro busybox ls /p` through the daemon, which proves the path is visible *from a container*, the thing that actually matters (Docker Desktop file-sharing settings included). For browsing, mount `$HOME` read-only into the installer as a convenience and fall back to typed paths elsewhere |
| Socket access = root on the host | Installer listens with a one-time token in the URL (Jupyter-style), printed only to the terminal. It binds to `127.0.0.1` by default; `--lan` binds 0.0.0.0 for headless servers, still with the token |
| Host facts (LAN IP, GPUs, /dev/dri, free disk, ports) | The bootstrap script collects them and passes them in as env/args; the installer re-probes through throwaway containers (`--gpus all nvidia-smi`, `--device /dev/dri`) where that's more reliable |
| Windows paths and line endings | `install.ps1` normalises `C:\\…` paths; templates use LF; `.env` is written by the container |

## Bootstrap invocation (illustrative)

```sh
docker run --rm -it --name instakob \
  -v /var/run/docker.sock:/var/run/docker.sock \
  -v "$DIR:$DIR" -v "$HOME:/host-home:ro" \
  -e INSTAKOB_DIR="$DIR" -e INSTAKOB_HOST_IP="$LAN_IP" \
  -p 127.0.0.1:8099:8099 \
  ghcr.io/kobbler-media/instakob:latest
```

## Compose layout the installer writes

One compose project per box, with profiles for the optional parts:

```
~/kobbler/
  instakob.json          # installer state (answers, versions, topology), no app settings
  .env                   # generated secrets + host paths, mode 600
  compose.yml            # rendered from instakob's templates for this box's role
  compose.gpu.yml        # only if GPU services were picked
  config/kobbler.toml    # created by kobbler itself on first boot; installer never edits it
  instakob, instakob.ps1 # re-run shortcuts
  backups/               # secrets bundle exports
```

The templates live in instakob and are rendered per role (`all-in-one`, `kobbler`,
`kobload`). The repos' own `docker-compose.yml` files stay as the dev and DIY path. Whether
the repo READMEs then point "Quickstart" at instakob is a decision for later (see phasing.md).

## Frontend

SvelteKit static build that reuses kobbler web's design tokens, type scale and shell components.
Promote what's needed out of `kobbler/web/src/lib/ui` + `styles` into `@koblibs/ui`
rather than copying, so the wizard looks like kobbler without a second fork of the styles. Live
progress over SSE from the installer (it already streams `docker compose pull` output and job
progress).
