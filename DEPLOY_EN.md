# Deployment Guide

A self-hosted PaperPhonePlus deployment contains only `server`, MySQL, Redis, and LiveKit. **Do not deploy a Web frontend and do not build or pull a `paperphone-plus-client` image.** The repository's `/client` directory is frontend source shared by the Android, iOS, Windows, and macOS clients; it is not a standalone deployment target.

Users enter the public **server backend URL** in a native client. The server-provided `LIVEKIT_URL` is used for all direct and group audio/video calls.

Uploads live on the server's persistent volume. Avatars and social/timeline media are permanent; private and group chat attachments default to 14 days via `CHAT_FILE_RETENTION_DAYS`. Existing R2 deployments can still trigger the read-only automatic migration by manually passing `R2_*` variables to the server during an upgrade. Docker Compose no longer preset them; remove them after migration.


## 2.8.5 single-account identity reset

Startup adds nullable `users.key_reset_id`. Upgrade both server and client to 2.8.5. Before resetting keys, check that the Profile footer reads `PaperPhonePlus v2.8.5`. Verify the account holder, back up data and end active calls. Issued LiveKit tokens are not revoked by an account reset.

In the home server’s admin Users list, choose **Reset identity keys** and type the exact username. Only this account loses its sessions, old public bundle and one-time prekeys. Password, TOTP, contacts and message records remain. Pause messaging until the user signs in on one trusted device with the updated build. Private keys stay on that device. Successful enrollment rotates group key epochs. A different device cannot replace the enrolled identity. Another reset is needed if those keys are lost.

Compare new safety numbers offline, repeat mutual verification and test new messages and calls. Old ciphertext may become unreadable without the old private keys.

## 2.8.5 encrypted calls

Upgrade the Rust server and every app together. Bundle the complete `client/dist`, including the LiveKit E2EE worker. Use a trusted `wss://` URL in production and replace default credentials. End legacy meetings before rollout. Previously issued tokens remain valid until expiry. Require Web Crypto, Workers and WebRTC encoded transforms. Verify audio, video, a third participant joining and leaving, and reconnects. Old clients and missing workers must fail closed. Media encryption does not hide signaling, meeting controls or membership. Verify identities separately.

## Upgrading both instances to 2.8.5

Back up MySQL, uploads and configuration first. Deploy the 2.8.5 backend on both instances. Startup adds `auto_delete` and `timer_version` to `federated_contacts` and `read_at` to `federated_private_messages`. Preserve existing volumes. Verify the image version before upgrading clients. The `latest` tag may lag behind source changes.

2.8.3 adds a nullable `remark` column to `federated_contacts` at startup. Keep both instances on the same release. The authenticated profile page uses the existing HTTPS notice and proof routes. Both servers must accept the friendship. Only the local instance stores the alias. An older or unreachable peer may leave the avatar and presence unavailable. WebFinger does not publish presence. Verify the full address, matching safety numbers and private alias on two test accounts.

Compose reads `.env` in the repository root. If your configuration lives in `server/.env`, merge the existing secrets first or consistently use `docker compose --env-file server/.env`. Keep existing database passwords. The server container uses `1.1.1.1` and `8.8.8.8` by default. Substitute reachable resolvers on restricted networks. Federated DNS and HTTP timeouts are 10 and 15 seconds respectively. For 502 responses inspect `docker compose logs server` and run `getent ahosts peer.example.org` inside each server container with the actual peer name.

Run `npm --prefix client ci` and `npm --prefix client run build` from the repository root. Bundle `client/dist` in each platform app. Verify `PaperPhonePlus v2.8.5` in Profile. Enable both peers and test image previews, quoted replies, receipts and auto-delete. Status updates travel asynchronously through the queue. Message expiry does not immediately erase stored attachments or downloaded copies.

## Signed messaging upgrade (current source)

The signed-protocol upgrade was included in 2.6.7. Back up MySQL and upload volumes, stop writes from old servers, then start the updated server to apply `server/src/db/schema.sql`. Coordinate upgrades of every client: older clients cannot parse signed envelopes or send new group messages. Startup checks critical migrations; inspect database permissions/logs if those checks fail.

Migration adds identity-verification messages, membership epochs, signed-group protocol state and a message commit barrier. Existing groups are migrated once to mandatory encryption and a new epoch. History is retained; already-lost keys cannot be recovered. See `client/tests/README.md` for isolated MySQL integration checks, including repeatable migration.

Contacts configure the same appearance password agreed only offline, then complete mutual verification in the contact profile. Group senders must privately verify every member first. Changed identity keys require an explicit offline recheck. Profile badges require both proofs and receipts; group badges indicate valid signatures, while missing keys leave content locked. The legacy `kem_pub` field holds an Ed25519 signing key; signed messaging uses X25519 and does not implement post-quantum identity registration. Uploaded file bytes retain their existing storage protection.

Optional Bark: set `BARK_ALLOWED_HOSTS=api.day.app`, adding self-hosted domains as a comma-separated allowlist. Authenticated clients manage subscriptions through GET/POST/DELETE `/api/push/bark` (POST `{ "endpoint": "https://api.day.app/<device-key>", "platform": "ios" }`) and test saved settings with POST `/api/push/bark/test` and `{}`. GET returns only a redacted endpoint hint. Existing FCM/APNs/ntfy configuration is preserved.

## Docker Compose + Nginx Deployment

You need a Linux host, Docker, Docker Compose, at least 2 GB RAM, and two domains pointed at the host (for example, `api.example.com` and `meeting.example.com`).

```bash
git clone https://github.com/619dev/Paperphone-plus.git
cd Paperphone-plus
test -e .env || cp server/.env.example .env
```

Set at least these values in `.env`:

```dotenv
JWT_SECRET=replace_with_a_long_random_value
MYSQL_ROOT_PASSWORD=replace_with_a_unique_root_password
DB_PASS=replace_with_the_database_password
REDIS_PASS=replace_with_the_redis_password
ADMIN_PASSWORD=replace_with_the_admin_password
LIVEKIT_URL=wss://meeting.example.com
LIVEKIT_API_KEY=replace_with_the_call_api_key
LIVEKIT_API_SECRET=replace_with_at_least_32_random_bytes
```

Keep database, Redis, and LiveKit credentials consistent with `docker-compose.yml`. FCM, ntfy, and APNS settings are optional.

### Start backend services

The Compose file already excludes the Web frontend; no manual YAML deletion is required.

```bash
docker compose pull
docker compose up -d
docker compose ps
docker compose logs -f server
```

You should see `server`, `mysql`, `redis`, and `livekit`. Server creates tables on first start and automatically migrates and verifies reliability, device-session, and character-set fields during upgrades. Back up MySQL before production upgrades; upgrade server first and update clients only after server is healthy.

### Configure the HTTPS reverse proxy

The supplied [Nginx configuration](deploy/nginx/paperphone-plus.conf) proxies only the backend API, admin endpoint, IM WebSocket, and LiveKit WebSocket. It does not serve frontend static files.

```bash
sudo mkdir -p /var/www/certbot
sudo cp deploy/nginx/paperphone-plus.conf /etc/nginx/sites-available/paperphone-plus
sudo nano /etc/nginx/sites-available/paperphone-plus
sudo certbot certonly --webroot -w /var/www/certbot -d api.example.com -d meeting.example.com
sudo ln -s /etc/nginx/sites-available/paperphone-plus /etc/nginx/sites-enabled/paperphone-plus
sudo nginx -t
sudo systemctl reload nginx
```

Replace the example domains and certificate paths. Open `80/tcp`, `443/tcp`, `7881/tcp`, and `7882/udp` in both host and cloud firewalls. Do not expose MySQL 3306 or Redis 6379 publicly.

### Verify

```bash
curl -fsS https://api.example.com/health
docker compose ps
docker compose logs --tail=100 server
```

Then enter `https://api.example.com` in an official native client and test registration, login, messages, uploads, and calls. It is normal for the API domain not to show a browser login page.

## Client Server Address

| Deployment | Address entered in the client |
|---|---|
| Docker Compose + Nginx | API domain, such as `https://api.example.com` |
| Local development | `http://localhost:3000` |

Supported user entry points are the Android, iOS, Windows, and macOS clients. Do not enter the LiveKit domain, a database address, a container name, or a `/client` directory location in the server-address field.

## Updates and Troubleshooting

```bash
docker compose pull
docker compose up -d
docker compose ps
docker compose logs -f server
```

- Docker: the only PaperPhonePlus application image currently published is `facilisvelox/paperphone-plus-server`.
- `/client` code is released through native client builds; do not deploy it to Vercel, Nginx, or a standalone Docker container.
- If a legacy environment still has a `paperphone-plus-client` container, it can be stopped and removed; it is no longer part of the deployment topology.

## account deletion upgrade

At startup, the server applies `server/src/db/schema.sql`, sets the default inactivity period to 12 months for existing accounts, and backfills the initial timestamp from registration, last-seen and session activity records. The first cleanup runs at server startup, followed by hourly checks. Back up MySQL before upgrading and confirm that accounts already beyond the default period can be removed.

Successful password sign-in and completed two-factor or recovery-code sign-in restart the countdown. Background token refresh leaves the countdown running. Ship the current shared frontend with platform clients to expose the period picker and password-confirmed immediate deletion under Profile → Account deletion.

### Password recovery with two-factor authentication

The startup patch also adds password reset state to existing users and two-factor enrollments. On updated clients, users with two-factor authentication already enabled can enter their username, a six-digit authenticator code, and a new password on the sign-in screen. Verification is limited to five attempts per account in a 30-minute window. Each authenticator time step can be used for a reset once. A successful reset revokes existing device sessions and returns the user to normal sign-in.

## federated timelines

- Set `FEDERATION_DOMAIN` to this instance’s public HTTPS hostname, such as `api.example.com`. Leave it empty to disable WebFinger. Set `FEDERATION_PUBLISH_TIMELINE=true` to let authors opt individual new posts into public sharing. Existing posts retain their visibility.
- Enable remote PaperPhonePlus hostnames under **Federated servers** in the admin dashboard. Each peer needs public HTTPS and IPv4. The client automatically displays enabled sources.
- Before upgrading, record any sources that existed only in the previous configuration file and add them in the dashboard. Existing dashboard entries persist. Docker Compose uses environment variables for the local hostname and publishing setting.
- Use `deploy/nginx/paperphone-plus.conf` to forward `/.well-known/webfinger` and `/federation/v1/timeline`. Users can look up accounts such as `bob1@example.com` on enabled peers. See below for federated friend and group setup.

Administrators can repair missing reciprocal friendship records for every account or for one account. Repair preserves pending and blocked relationships.

### Federated friends and groups

Set each instance’s own `FEDERATION_DOMAIN` and enable the other instance in both admin dashboards. Each instance needs public HTTPS and IPv4 connectivity to the other. The updated Nginx configuration proxies `/federation/v1/contacts/` and `/federation/v1/groups/`.

Enter the full address, such as `bob1@example.com`, in Contacts to send a friend request. A background queue delivers requests and acceptances over HTTPS and retries failures. Accepted friends appear in Chats and can exchange encrypted messages, stickers, voice notes, photos, videos and files. Removing a friend affects the local list. Replaying an old event cannot restore the removed relationship.

Group owners can invite accepted remote contacts or generate a federated QR code in the existing group’s information page. Scan or accept on the invitee’s own instance. Once the host admits the account, the group appears in the regular group list. Local and remote members share a roster of up to 2,000 accounts. Membership changes advance the existing Sender Key epoch. Remote users can read messages from their admission onward. Voice and video calls are local.

New group images, videos, voice messages, and files are encrypted with per-attachment AES-GCM keys before upload, up to 64 MiB per attachment. The encrypted group message carries the key, and recipients download ciphertext over HTTPS from the sender’s server. Update the client and server on both instances.

Verify WebFinger, event delivery, and group routes over HTTPS on both instances. The attachment server must allow clients to download ciphertext from `/api/files/temporary/`. Back up MySQL before the upgrade. Server startup migrates the group roster and Sender Key schema. Attachments remain subject to the uploading server’s file retention period. [Two-instance acceptance checklist](client/tests/README.md#cross-server-encrypted-group-acceptance)

Open a video post and return. Check the scroll position and network requests after reconnecting. Media may need to download again if both stores are unavailable or full. Text appearance remains locked at startup until the user unlocks it in Message privacy.

## upgrade and timeline maintenance

Rebuild and deploy the server image using the existing MySQL database, uploads volume and Nginx configuration. The Docker image includes FFmpeg. For a standalone binary, make `ffmpeg` and `ffprobe` available on the service account's `PATH` and give it write access to `UPLOAD_DIR/permanent`.

In **Timeline maintenance**, select **Repair video covers**. The background job fills missing covers and replaces black covers on locally stored videos. After a black opening, it samples later timestamps and scans sequentially if necessary. Repaired covers get new JPEG URLs. Unreadable videos and runs that find no usable frame count as extraction failures. Valid covers are kept, and videos unavailable locally are skipped. Retry interrupted runs and refresh the timeline to see the results.

Both visibility actions require confirmation and apply to existing local posts. With `FEDERATION_PUBLISH_TIMELINE=true`, allowing publication also lets peers read older posts. Disallowing publication removes posts from this server's federation feed. Copies already stored by peers are subject to their own cache policies.

New posts default to federated visibility when the server enables publishing. Clear the checkbox to post locally. Profile highlights Message privacy when text appearance is enabled and locked. The reminder opt-out is stored locally for the account.

In **Timeline maintenance**, run **Repair video covers**. A usable frame gets a fresh JPEG URL. If a confirmed black cover cannot be replaced, the job clears the post’s cover reference. Old black cover images in permanent storage are deleted only when no other media or avatar references them. Refresh the timeline after the job completes. Timeline and Moments uploads use the same browser cover picker, which shows a message and omits the cover when it finds no usable frame.
