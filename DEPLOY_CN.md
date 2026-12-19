# 📦 部署指南

PaperPhonePlus 的自托管部署只包含 `server`、MySQL、Redis 和 LiveKit。**不部署 Web 前端，也不需要构建或拉取 `paperphone-plus-client` 镜像。** 仓库中的 `/client` 目录仅用于 Android、iOS、Windows 和 macOS 客户端共享前端代码，不是独立部署入口。

客户端登录时填写公开的 **server 后端地址**。`LIVEKIT_URL` 由 server 下发，用于 1:1 和群组音视频通话。

上传文件保存在 server 的持久卷中。头像、群头像、朋友圈及时间线媒体永久保存；私聊和群聊附件由 `CHAT_FILE_RETENTION_DAYS` 控制，默认 14 天。旧 R2 实例仍可在升级时手动向 server 传入 `R2_*` 环境变量，以触发只读自动迁移；Docker Compose不再预置这些变量，迁移完成后应删除。


## 2.8.5 单账号身份密钥重置

新版服务启动时为 `users` 增加可空的 `key_reset_id`。请同时升级客户端和服务端至 2.8.5。重置前，确认个人信息页底部显示 `PaperPhonePlus v2.8.5`。先备份数据，确认用户身份并结束通话。重置不会撤销已经签发的 LiveKit 令牌。

1. 在账号所属服务器的管理后台打开用户列表。找到目标账号，选择「重置身份密钥」，输入完整用户名确认。此操作没有批量入口。
2. 所有设备会话失效，旧公钥和一次性预密钥被清除。等待重新登录期间请暂停发消息。密码、两步验证、好友关系和消息记录保留。丢失旧私钥后，旧密文可能无法恢复。
3. 只在指定的可信设备登录，按原设置完成两步验证。客户端生成并保存新私钥，服务器仅接收公钥、签名和预密钥。首次成功登录后其他设备不可覆盖这套密钥。换机或丢失私钥需重新执行重置。
4. 双方线下核对新的安全号码，重新发起双向身份验证，再测试新消息、群消息和音视频。不要忽略密钥变更警告。此操作不能恢复历史密文，也不能解决 LiveKit 或系统权限配置问题。

## 2.8.5 加密通话升级

同时更新 Rust 服务端和各端应用，重新打包整个 `client/dist`，包括 `assets/livekit-client.e2ee.worker-*.js`。生产环境设置 `LIVEKIT_URL=wss://meeting.example.com` 并使用自己的域名和有效证书。只有本机开发可用明文 WebSocket。请替换默认 API 密钥，勿将密钥放进客户端。升级前结束旧会议并确认旧房间已关闭，已签发的旧令牌不会自动失效。

客户端需要 Web Crypto、Worker 和 WebRTC 编码帧转换支持。用两台设备分别验证语音、视频，再让第三台设备加入和退出群会议。检查切换摄像头、静音、重连和换钥。旧版本、缺失 Worker 或未加密轨道必须无法继续通话。锁标识表示媒体加密，好友身份验证需另行核对。信令、会议控制、成员名单与流量信息不属于媒体加密范围。

## 2.8.5 双站升级

先备份 MySQL、上传卷和配置文件。在两站分别部署 2.8.5 服务端，启动时自动为 `federated_contacts` 添加 `auto_delete` 和 `timer_version`，为 `federated_private_messages` 添加 `read_at`。保留原有数据卷。确认镜像版本后再升级客户端，拉取 `latest` 不保证已包含本次源码更新。

2.8.3 启动时会为 `federated_contacts` 增加可空的 `remark` 字段。两站都应升级。跨服资料通过现有 HTTPS 通知和回查接口获取，需要两站均确认好友关系。备注仅存于本服。旧版或暂时不可达的分站可能无法返回头像及在线状态。公开的 WebFinger 不发布在线状态。用两个测试账号核对完整地址、安全号码和备注隔离。

Compose 从仓库根目录的 `.env` 读取变量。旧安装若只配置了 `server/.env`，请先合并该文件中的现有密钥，或始终使用 `docker compose --env-file server/.env`。不要重置已有数据库密码。服务容器默认使用 `1.1.1.1` 和 `8.8.8.8`，部署网络无法访问时改为可用的递归 DNS。跨服 DNS 和 HTTP 超时分别为 10 秒和 15 秒。遇到 502，检查 `docker compose logs server`，并在两站容器中分别运行 `getent ahosts 对方域名`。

在仓库根目录运行 `npm --prefix client ci` 和 `npm --prefix client run build`，将 `client/dist` 打包进各平台应用。确认个人信息页底部显示 `PaperPhonePlus v2.8.5`。两站互相启用后，测试图片预览、引用、回执和自动删除。跨服状态经队列异步投递，删除消息不会立即清除单独存储的文件或对方已保存的副本。

## 签名与身份验证升级（当前源码）

2.6.7 已同步 Lite 安全协议。升级前备份 MySQL 与上传卷；停止旧服务端写入，再启动新版服务端执行 `server/src/db/schema.sql` 自动迁移，并协调升级全部客户端。启动会检查关键迁移，失败时须检查数据库权限与日志。旧客户端不能解析新签名信封，无法发送新群消息。

迁移新增身份验证消息类型、群成员代次、签名协议状态及消息提交顺序屏障；现有群一次性开启加密并推进代次，不能再关闭。已有历史保留；已丢失的旧密钥无法恢复。可先在隔离 MySQL 上运行 `client/tests/README.md` 中的集成测试，验证重复迁移和历史兼容性。

用户在“消息隐私”设置相同的、仅在线下约定的文本外观密码，然后在联系人资料页完成双向验证。群消息发送前需私聊验证每名成员；身份密钥变化须线下重新核对并手动发起验证。绿色身份标记表示双向证明与回执通过，群消息绿色标记表示签名通过；缺少解密密钥时正文仍锁定。`kem_pub` 是历史命名，当前实际承载 Ed25519 签名公钥；签名消息使用 X25519，不能宣称已实现后量子身份注册。群聊及跨服私聊附件在客户端加密后上传。

可选 Bark：`BARK_ALLOWED_HOSTS=api.day.app`，自建服务用逗号分隔添加允许的域名。已登录客户端可用 `/api/push/bark` GET/POST/DELETE 管理订阅（POST 为 `{ "endpoint": "https://api.day.app/<device-key>", "platform": "ios" }`），用 `/api/push/bark/test` POST `{}` 测试已保存配置。查询仅返回脱敏地址，不改变现有 FCM/APNs/ntfy 配置。

## Docker Compose + Nginx 部署

需要 Linux 服务器、Docker、Docker Compose、至少 2 GB 内存，以及两个已解析到服务器的域名（例如 `api.example.com` 和 `meeting.example.com`）。

```bash
git clone https://github.com/619dev/Paperphone-plus.git
cd Paperphone-plus
test -e .env || cp server/.env.example .env
```

编辑 `.env`，至少设置：

```dotenv
JWT_SECRET=请替换为长随机字符串
MYSQL_ROOT_PASSWORD=replace_with_a_unique_root_password
DB_PASS=请替换为数据库密码
REDIS_PASS=请替换为Redis密码
ADMIN_PASSWORD=请替换为管理后台密码
LIVEKIT_URL=wss://meeting.example.com
LIVEKIT_API_KEY=请替换为通话API密钥
LIVEKIT_API_SECRET=请替换为至少32字节的随机密钥
```

确保数据库、Redis 和 LiveKit 的密码/密钥与 `docker-compose.yml` 使用的值一致。FCM、ntfy、APNS 等配置均为按需启用。

### 启动后端服务

Compose 文件已经不含 Web 前端服务，无需手动删除任何段落。

```bash
docker compose pull
docker compose up -d
docker compose ps
docker compose logs -f server
```

应看到 `server`、`mysql`、`redis`、`livekit` 四个服务。server 首次启动会创建数据库表；升级时会自动迁移并验证可靠消息、设备会话和字符集字段。生产升级前先备份 MySQL，并先升级 server、确认健康后再更新客户端。

### 配置 HTTPS 反向代理

仓库提供的 [Nginx 配置](deploy/nginx/paperphone-plus.conf)只代理后端 API、管理后台、IM WebSocket 和 LiveKit WebSocket，不提供前端静态文件。

```bash
sudo mkdir -p /var/www/certbot
sudo cp deploy/nginx/paperphone-plus.conf /etc/nginx/sites-available/paperphone-plus
sudo nano /etc/nginx/sites-available/paperphone-plus
sudo certbot certonly --webroot -w /var/www/certbot -d api.example.com -d meeting.example.com
sudo ln -s /etc/nginx/sites-available/paperphone-plus /etc/nginx/sites-enabled/paperphone-plus
sudo nginx -t
sudo systemctl reload nginx
```

将配置中的域名和证书路径替换为实际值。同时在主机防火墙和云安全组开放 `80/tcp`、`443/tcp`、`7881/tcp`、`7882/udp`。不要公开 MySQL 3306 或 Redis 6379。

### 验证

```bash
curl -fsS https://api.example.com/health
docker compose ps
docker compose logs --tail=100 server
```

然后在官方原生客户端中填写 `https://api.example.com`，测试注册、登录、消息、上传和通话。浏览器访问 API 域名不会出现登录网页，这是正常现象。

## 客户端服务器地址

| 部署方式 | 客户端填写的地址 |
|---|---|
| Docker Compose + Nginx | API 域名，例如 `https://api.example.com` |
| 本地开发 | `http://localhost:3000` |

支持的用户入口是 Android、iOS、Windows 和 macOS 客户端。不要把 LiveKit 域名、数据库地址、容器名或 `/client` 目录地址填入服务器地址框。

## 更新与故障排查

```bash
docker compose pull
docker compose up -d
docker compose ps
docker compose logs -f server
```

- Docker：当前只发布 `facilisvelox/paperphone-plus-server` 应用镜像。
- `/client` 的代码随原生客户端版本发布，不部署到 Vercel、Nginx 或独立 Docker 容器。
- 若旧环境还存在 `paperphone-plus-client` 容器，可停止并删除；它不再属于当前部署拓扑。

## 账号删除升级

服务端启动时自动执行 `server/src/db/schema.sql`，为所有旧账号设定 12 个月的未登录期限，并根据注册时间、最后在线时间和会话活动记录补齐初始时间。服务启动时会立即检查到期账号，之后每小时检查一次。升级前备份 MySQL，并确认已有活动记录已超过默认期限的账号可以被清理。

成功完成密码登录、双因素验证或恢复码登录会重新计时。会话令牌的后台刷新不会重新计时。将最新版共用前端打包到客户端后，可在「个人资料 → 账号删除」修改期限，或输入密码确认立即删除账号。

### 双因素验证找回密码

同一启动补丁会为现有账号和双因素验证配置补齐密码重置状态。客户端更新后，已启用双因素验证的用户可在登录页输入用户名、验证器应用的六位验证码及新密码。每个账号在 30 分钟窗口内最多提交五次验证，已用于重置的验证码时间步无法再次重置。成功后撤销原有设备会话，并返回正常登录流程。

## 跨服时间线

- 在服务端环境中设置 `FEDERATION_DOMAIN`，填写本实例的公开 HTTPS 域名，例如 `api.example.com`。置空会关闭 WebFinger。设置 `FEDERATION_PUBLISH_TIMELINE=true` 后，发帖人可以逐条公开新帖。已有帖子保留原有可见范围。
- 在管理后台的「跨服服务器」中启用远端 PaperPhonePlus 域名。远端需要公开 HTTPS 和 IPv4。客户端自动显示后台启用的来源。
- 升级前记录旧文件里的来源，并在后台录入。数据库已有的后台来源会保留。Docker Compose 使用环境变量提供本服域名和发布开关。
- 使用 `deploy/nginx/paperphone-plus.conf` 转发 `/.well-known/webfinger` 和 `/federation/v1/timeline`。启用的远端服务器支持按 `bob1@example.com` 查询账号。跨服好友和群聊的部署步骤见下文。

进入管理后台可以修复缺失的反向好友关系，也可以指定账号。修复会跳过待确认和已拉黑的关系。

### 跨服好友与群聊

两台服务器分别配置自己的 `FEDERATION_DOMAIN`，并在各自管理后台启用对方域名。双方须能通过公开 HTTPS 和 IPv4 直连。部署新版 Nginx 配置后，跨服请求使用 `/federation/v1/contacts/` 和 `/federation/v1/groups/`。

在「通讯录」输入完整地址（例如 `bob1@example.com`）并发送好友申请。两台服务器通过后台队列投递申请和确认，失败后重试。对方接受后，双方可从聊天列表进入加密私聊，发送文字、贴纸、语音消息、图片、视频和文件。移除好友只更改本地列表，重复到达的旧事件不会恢复已删除的关系。

群主可以邀请已确认的跨服好友，也可以在原群的群资料页生成跨服二维码。接收者在自己的实例接受邀请或扫码。群归属服确认后，群聊会出现在原有群聊列表中。本服和外服成员共用同一个群成员名单，最多 2000 人。客户端在成员变更后使用新版本的 Sender Key，外服成员只能读取加入后的消息。音视频通话仅限本服成员。

新发送的群图片、视频、语音消息和文件在上传前使用独立的 AES-GCM 密钥加密，单文件上限 64 MiB。附件的密钥在加密群消息中分发，收件客户端通过发送者服务器的 HTTPS 文件地址取回密文。两台实例均需同步更新客户端和服务端。

在两台服务器分别确认 WebFinger、跨服投递和群聊路由能通过 HTTPS 访问。附件所在实例必须允许客户端从 `/api/files/temporary/` 下载密文。升级时备份 MySQL，由服务端启动流程更新群成员查询和 Sender Key 数据结构。跨服附件仍受上传服务器的文件保留期限制。 [双机验收步骤](client/tests/README.md#cross-server-encrypted-group-acceptance)

打开视频贴文再返回，检查阅读位置和重复下载。重连后应复用本地媒体。存储空间不足或两种存储均不可用时，媒体可能需要重新下载。启动时保持文本外观加密锁定，用户可在「消息隐私」中解锁。

## 服务端升级与时间线维护

重新构建并部署服务端镜像，沿用现有 MySQL、上传卷和 Nginx 配置。Docker 镜像已包含 FFmpeg。直接运行服务端二进制时，确保运行账号能从 `PATH` 找到 `ffmpeg` 和 `ffprobe`，并能写入 `UPLOAD_DIR/permanent`。

登录后台后打开「时间线维护」，点击「一键修复视频封面」。任务逐批读取本服上传卷的视频，补齐缺失封面并检查已有黑屏封面。遇到黑场时会随机在视频后段取帧，必要时顺序扫描。有效画面以新的 JPEG 地址保存。没有可用画面或无法解码时计入提取失败。保留正常封面，跳过没有本地视频的贴文。任务中断后可以重试，任务结束后刷新时间线查看结果。

两个公开权限按钮都需要确认，只修改操作时已经存在的本服贴文。启用 `FEDERATION_PUBLISH_TIMELINE=true` 时，允许公开的旧贴文也可以被外服读取。禁止公开后，本服停止向跨服端点提供这些贴文，外服已经保存的副本仍取决于对方的缓存。

服务器启用跨服发布时，新贴文默认勾选跨服公开，取消勾选可仅发布到本服。进入个人信息页时，已启用但锁定的文本外观会触发「消息隐私」红框提示。「下次不再提示」按账号保存在当前客户端。

打开「时间线维护」点击「一键修复视频封面」。任务检查本服视频贴文的已有封面。找到可用画面时用新 JPEG 替换旧封面地址。确认旧封面为黑屏且找不到可用画面时清除贴文的封面引用，已确认无其他媒体或头像引用的旧黑屏封面图片会从永久上传目录删除。完成后刷新时间线查看结果。新版客户端上传时间线或朋友圈视频时也会筛除黑屏，找不到可用画面时提示并使用无封面占位图。
