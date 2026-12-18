# Re-running: reconfigure, repair, upgrade

## Finding the install

The bootstrap script looks for `instakob.json` in, in order: `--dir`, the current directory,
`~/kobbler`. Failing that, it asks Docker for containers labelled
`dev.kobbler.instakob.dir=<path>`; every rendered service carries that label, so the install is
found even if the user forgot where it went.

## What `instakob.json` holds (and doesn't)

Holds: role, topology, chosen extras, host paths, ports, image tags, installer version, the
pairing state. **Not** app settings (TMDB key, indexers, users). Those are read live from the
apps' APIs on every run. Secrets stay in `.env` only.

## Overview screen (re-run landing page)

The wizard's step list becomes a dashboard: each step shows its status pill, and clicking one
opens that step pre-filled. Above it are the **doctor checks**, each with a one-click fix where
one exists:

| Check | Fix offered |
|---|---|
| All containers running & healthy | `up -d`; show logs of the failing one |
| api can reach Postgres (password drift: `.env` changed after init) | restore the old password from the backup, or explain `down -v` (destructive, typed confirmation) |
| NATS reachable from kobbler and kobload, token accepted | re-sync token to both `.env`s, restart both apis |
| Meili key valid, index present | re-sync key / trigger reindex |
| Media folders visible inside the api container, writable if expected | re-mount, permission hint (uid) |
| kobload connection test + ingest token still valid | re-mint token, re-set URL |
| TMDB key valid | re-enter |
| Each indexer / download client healthy | open step 9/10 at that item |
| Download client's completed dir maps under kobload's `/downloads` | re-mount |
| Disk space on media + docker volumes | warning only |
| Images behind latest release | Upgrade button |
| GPU services healthy, models present | restart / re-pull |

The same checks back a `instakob doctor` CLI mode that prints the table and exits non-zero on
failure, for headless boxes.

## Idempotency rules

- Compose and `.env` are fully re-rendered from `instakob.json` + existing `.env` secrets.
  A secret is never regenerated unless the user hits "Rotate", because Postgres keeps its
  original password. Previous versions are kept as `.env.<timestamp>`.
- App objects (media roots, tokens, indexers, clients, users) are matched by a natural key and
  updated in place. The installer tags what it creates (e.g. token label `instakob`) so
  rotation replaces only its own.
- Steps that change compose (step 4, ports, folders) end with `up -d`, which only recreates
  the changed services.

## Uninstall (built)

"Remove…" on the overview runs `compose down --remove-orphans`. By default that's all, so the
library, accounts and settings stay in Docker's volumes and the install folder, the overview
shows "Kobbler is stopped" on the next run, and "Start Kobbler" brings it back. Ticking "Also
delete the library and settings" adds `--volumes` and removes setup's own files (`compose.yml`,
`.env` and its backups, `instakob.json`, `config/`, the `instakob` shortcut). Media and
download folders are never touched, including the default ones inside the install folder.

## Upgrade

"Upgrade" = pull the new instakob image (re-exec itself), re-render templates for the new tags,
`docker compose pull && up -d`, then re-run the doctor. Database migrations run on api boot as
they do today. Show release notes from the GitHub releases.

## Lost admin password

"I can't sign in" on the overview → reset through the api container (`docker compose exec api
kobbler admin reset-password <email>`, app-changes.md), new password shown once. Same for
kobload.

## Moving / uninstalling

- "Move to another computer": export the secrets bundle + `pg_dump` of both DBs
  (kobbler's own backup feature where it exists) → restore mode on the new box. v2.
- Uninstall: `down` (keep data) vs `down -v` + delete dir (typed confirmation). Media folders
  are never touched.
