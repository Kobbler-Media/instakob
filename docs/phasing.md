# Phasing and open decisions

## Build order

1. **Skeleton** (done 2026-12-18): bootstrap script (Linux), installer container with the one-time
   token, template rendering, launch + health wait, overview with container status and repair.
   All-in-one and Kobbler-only. Address step (LAN or own domain → `public_url`) and uninstall
(keep or delete data). App changes: K1, L7. Tested end to end against the published
   `latest` images. Kobbler only honours `ADMIN_PASSWORD` once a release includes K1; until
   then its first admin still gets a generated password in the api log.
2. **Kobbler app setup**: steps 2, 3, 5, 6, 7, 11, 13. App changes: K3, K5, K6, K8.
3. **Kobload all-in-one**: steps 8–10 with shared NATS, bundled Transmission, debrid, Prowlarr.
   App changes: L1, L4, L5, L6.
4. **Progress screen**: step 12 on K4.
5. **Re-run & doctor**: overview checks, rotate, upgrade, reset password (K2, L2), `instakob doctor`.
6. **Split install**: pairing code, LAN-bound NATS, kobload-role wizard, report-back (L3).
7. **macOS / Windows**: `install.ps1`, Docker Desktop path quirks, file-sharing checks. Mostly
   testing, since the container approach already does the heavy lifting.
8. **GPU extras**: C1, detection, licence gate, background model pulls.
9. **Polish**: secrets backup bundle, move-to-new-box restore, CI headless test (C4).

## Open decisions

1. **Repo**: `instakob` as an eighth public repo under Kobbler-Media, or a directory inside
   kobbler? A separate repo fits "installer moves with releases of both apps". This directory
   is the plan, until that's decided.
2. **README quickstarts**: once instakob works, do kobbler/kobload READMEs lead with the curl line
   and demote the compose quickstart to "Manual install"? (Recommended.)
3. **CPU fallback for skip detection**: offer `embed-vision` on the llama.cpp CPU image when
   there's no GPU (slow, but skip intro works), or keep smart features GPU-only?
4. **Bundled download client**: Transmission only, or also qBittorrent? Transmission is the only
   torrent client kobload supports today.
5. **Install URL / domain** for `curl … | sh`.
6. **NATS per-service credentials** (accounts instead of one shared token) for split installs:
   v1 or later?
7. **Installer lifetime**: exit when done (default here) vs keep a tiny always-on "admin
   console" container. Exiting avoids leaving a socket-holding container on the LAN.
