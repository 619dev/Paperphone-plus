🌐 **其他语言 / Other Languages:** [English](README_EN.md) · [日本語](README_JA.md) · [한국어](README_KO.md) · [Français](README_FR.md) · [Deutsch](README_DE.md) · [Русский](README_RU.md) · [Español](README_ES.md)

一款微信风格的端对端加密即时通讯应用，采用无状态 ECDH + XSalsa20-Poly1305 逐消息加密，支持 Android、iOS、Windows、macOS 原生客户端与服务器本地文件存储。

[![Rust](https://img.shields.io/badge/Rust-stable-orange)](#) [![React](https://img.shields.io/badge/React-19-blue)](#) [![TypeScript](https://img.shields.io/badge/TypeScript-5.7-blue)](#) [![MySQL](https://img.shields.io/badge/MySQL-8.0-blue)](#) [![Redis](https://img.shields.io/badge/Redis-7.x-red)](#) [![WebRTC](https://img.shields.io/badge/WebRTC-LiveKit%20SFU-orange)](#) [![License: AGPL v3](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](LICENSE)


[![Version](https://img.shields.io/badge/版本-2.8.4-orange)](client/package.json) [![Server](https://img.shields.io/badge/Server-2.8.5-blue)](server/Cargo.toml)

**服务端 2.8.5** 在管理后台的用户列表中可单独重置身份密钥。先安装本次提交的客户端，再从一台可信设备登录并重新验证好友。旧密文可能无法恢复。 [↗](DEPLOY_CN.md)

**2.8.4** 本服语音、视频通话和群会议强制使用端到端媒体加密。请同步升级客户端和服务端。不支持加密时通话会停止，不会切换到未加密模式。 [LiveKit](MEETING_DEPLOYMENT.md)

**2.8.3** 在联系人列表中点按跨服好友的名字，或在聊天中点按标题，即可查看头像、昵称、完整账号和在线状态，设置备注、发送消息、验证身份、核对安全号码或移除好友。跨服资料页不显示通话按钮。双方服务器和客户端均需更新到 2.8.3。 备注仅保存在你的服务器，不会发送给对方。 朋友圈仅限本服好友，跨服好友无法互看朋友圈。

**2.8.2** 跨服私聊与本服私聊使用同一界面。可引用回复、批量下载、发送贴纸、图片、视频、语音消息和文件。会话内隐藏底部导航，跨服不提供语音或视频通话。 双方的客户端和服务器均升级到 2.8.2 后，可同步已读回执、输入提示和自动删除期限。 每个加密附件最多 64 MiB。

<details>
<summary>2.6.7–2.8.0</summary>

**2.8.0** 后台重扫本服视频贴文，补齐缺失封面并移除黑屏封面。服务端和共享前端都会尝试从视频后段选取非黑屏画面，找不到时贴文显示无封面占位图。

**服务端 2.7.9**「一键修复视频封面」可补齐缺失的封面并替换黑屏截图。遇到黑场时从后续时间段随机抽帧，必要时在限时内顺序扫描。

**服务端 2.7.8** 在管理后台新增「时间线维护」。可以批量补齐本地视频缺失的封面，并统一允许或禁止现有本服贴文公开到跨服时间线。后台支持八种语言。跨服公开仍受服务器发布总开关控制。

**客户端 2.7.8** 服务器允许跨服发布时，新建时间线贴文默认勾选「公开到跨服时间线」，取消勾选即可仅发到本服。文本外观已启用且处于锁定状态时，个人信息页会用红框标出「消息隐私」。可以关闭本次提示，或勾选「下次不再提示」。

**2.7.7** 从贴文详情返回时，时间线会保留原来的阅读位置。列表只加载封面，打开详情后才下载视频。列表和详情缓存五分钟内可直接复用，也可手动刷新。已缓存的媒体在重连后仍可使用。启动时不再弹出文本外观密码提示，需要时请到「消息隐私」手动解锁。

**2.7.2** 跨服时间线由管理后台统一配置，客户端自动显示已启用的来源。在通讯录中用 `bob1@example.com` 搜索并添加外服好友，确认后可以端到端加密私聊文字。群主可邀请外服好友，也可生成跨服入群二维码。所有成员在原有群聊入口共享同一份名单，最多 2000 人。群图片、视频、语音消息和文件在上传前加密，群语音和视频通话仅限本服成员。 [部署说明](DEPLOY_CN.md#跨服好友与群聊)

**2.6.8**：共享前端统一使用 Lucide 界面图标，包括私聊双方验证后的绿色对勾、群消息状态、通话、扫码和设置。聊天仍可发送 Emoji 和贴纸，并保留最近使用的 Emoji。

**2.6.7**：在「个人资料 → 账号删除」中，可以选择连续 3 个月、6 个月、1 年、2 年或 3 年未登录时自动删除账号，默认 1 年。每次成功登录都会重新计时。同一页面也可以输入密码确认立即删除账号。

登录页的「忘记密码？」可用用户名和验证器应用的六位验证码设置新密码。只有提前启用双因素验证的账号才能找回。重置后旧设备会退出登录。

</details>

[![Google Play](https://img.shields.io/badge/Google%20Play-下载-green?logo=google-play)](https://play.google.com/store/apps/details?id=com.fm619.paperphoneplus)
[![F-Droid](https://img.shields.io/badge/F--Droid-下载-1976D2?logo=f-droid)](https://f-droid.org/zh_Hans/packages/com.fm619.paperphoneplus/)
[![App Store](https://img.shields.io/badge/App%20Store-下载-blue?logo=apple)](https://apps.apple.com/us/app/paperphoneplus/id6769265178)
[![Windows](https://img.shields.io/badge/Windows-客户端下载-blue?logo=windows)](https://github.com/619dev/ppp-win/releases)
[![Mac](https://img.shields.io/badge/Mac-客户端下载-black?logo=apple)](https://github.com/619dev/ppp-mac/releases)

---

<details>
<summary>📸 截图预览（点击展开）</summary>


<img width=30% height=30% src="screenshot/ui1.png" alt="ui1">
<img width=30% height=30% src="screenshot/ui2.png" alt="ui2">
<img width=30% height=30% src="screenshot/ui3.png" alt="ui3">
<img width=30% height=30% src="screenshot/ui4.png" alt="ui4">
<img width=30% height=30% src="screenshot/ui5.png" alt="ui5">
<img width=30% height=30% src="screenshot/ui6.png" alt="ui6">
<img width=30% height=30% src="screenshot/ui7.png" alt="ui7">
<img width=30% height=30% src="screenshot/ui8.png" alt="ui8">
<img width=30% height=30% src="screenshot/ui9.png" alt="ui9">
<img width=30% height=30% src="screenshot/ui10.png" alt="ui10">
<img width=30% height=30% src="screenshot/ui11.png" alt="ui11">
<img width=30% height=30% src="screenshot/ui12.png" alt="ui12">
<img width=30% height=30% src="screenshot/ui13.png" alt="ui13">
<img width=30% height=30% src="screenshot/ui14.png" alt="ui14">
<img width=30% height=30% src="screenshot/ui15.png" alt="ui15">
<img width=30% height=30% src="screenshot/ui16.png" alt="ui16">
<img width=30% height=30% src="screenshot/ui17.png" alt="ui17">
<img width=30% height=30% src="screenshot/ui18.png" alt="ui18">
<img width=30% height=30% src="screenshot/ui19.png" alt="ui19">
<img width=30% height=30% src="screenshot/ui20.png" alt="ui20">
<img width=30% height=30% src="screenshot/ui21.png" alt="ui21">
</details>

## 特性
| 功能 | 说明 |
|------|------|
| 🔐 端对端加密 | 私聊消息使用 X25519 加密协商和 Ed25519 签名。请通过可信渠道核对安全号码。 |
| 🗝️ 零知识加密保护 | 对加密会话内容，服务器只存储密文，但仍会处理账号、好友/群组、路由和推送等必要元数据。身份私钥与 Sender Key 仅在本地保存：Web 使用 AES-GCM 包装的 IndexedDB，Android、iOS、Windows 和 macOS 客户端使用操作系统安全存储 |
| 🎭 文本外观与额外加密 | 在“个人信息 > 消息隐私”中为本设备所有聊天设置额外密码，并将正文转换为 8 种可选文本外观；支持手动锁定和离开前台后自动锁定 |
| 📹 视频/语音通话 | 1:1 私聊和群会议统一使用 LiveKit SFU（最多100人），主席全员静音、讲课模式 |
| 🎙️ 变声功能 | 语音消息 / 1v1 通话 / 群组通话均支持实时变声，3 档可选（0.8x 低沉 / 1.0x 正常 / 1.2x 尖锐），基于 Web Audio API 音频处理链 |
| 📱 会话保持 | 30 分钟 Access Token + 90 天设备 Refresh Token 自动续期；网络/IP/VPN/代理变化时自动重建连接，仅在设备会话被撤销或长期凭证失效时要求重新登录 |
| 📨 可靠消息同步 | WebSocket 双向心跳与半死连接检测、持久化发件箱、客户端消息 ID 幂等、服务端序号增量同步；即使通知到达但实时连接丢包，重连后也会自动补齐 |
| 📴 离线访问 | 按账户隔离缓存联系人、群组、每会话最多 2000 条聊天记录、朋友圈、时间线及媒体；离线发送进入本地队列，联网后自动重试；可在个人资料中手动清理 |
| 🔎 Unicode 好友搜索 | 中文输入法组合状态保护、NFC 归一化与 UTF-8 参数编码，支持可靠搜索中文用户名和昵称 |
| 👥 群聊 | 群聊最多 2,000 人，采用 Sender Key 加密和消息签名。成员变动后更新密钥。 |
| 👫 好友系统 | 添加好友需对方审核，支持 512 字验证消息；备注名称；好友标签分组 |
| ⏱️ 消息自动删除 | 5 档可选（永不/1天/3天/1周/1月），私聊双方均可设置，群聊群主专属 |
| 🔔 原生消息推送 | FCM + ntfy + APNS，支持 Android 与 iOS 客户端离线通知 |
| 🌐 多语言 | 中文、英文、日语、韩语、法语、德语、俄语、西班牙语（自动检测 + 手动切换） |
| 📱 iOS 原生客户端 | 使用系统安全存储与 APNS，连接自托管后端 |
| 📱 Android 原生 App | 已上架 [Google Play](https://play.google.com/store/apps/details?id=com.fm619.paperphoneplus) 和 [F-Droid](https://f-droid.org/zh_Hans/packages/com.fm619.paperphoneplus/)，支持 FCM 推送通知 |
| 📱 iOS 原生 App | 已上架 [App Store](https://apps.apple.com/us/app/paperphoneplus/id6769265178)，支持 APNS 推送通知 |
| 🖥️ Windows 桌面客户端 | 原生 Windows 桌面应用，[点击下载](https://github.com/619dev/ppp-win/releases) |
| 🍎 Mac 桌面客户端 | 原生 Mac 桌面应用，[点击下载](https://github.com/619dev/ppp-mac/releases) |
| 💬 消息功能 | 文字、图片、视频、文档、语音、Emoji、Telegram 贴纸包和已读状态；支持一次选择最多 20 条文件消息批量下载 |
| 📤 文件上传 | 单文件最大 500MB，本地持久化存储，聊天附件默认保留 14 天，带进度条动画 |
| 🌐 朋友圈 | 发动态（文字+最多9张图或1个视频≤10分钟）、点赞（显示好友头像）、评论、标签可见性控制 |
| 👤 个人资料 | 联系人资料页（头像/昵称/朋友圈动态），支持「不看此人朋友圈」与「不让他看我的朋友圈」双向隐私控制 |
| 📰 时间线 | 小红书风格公开发帖区——双列瀑布流布局，图片/视频+文字（最多50个媒体、2000字），支持匿名发帖、点赞、评论 |
| 🏷️ 好友标签 | 为好友设置多个标签（12色预设调色板），按标签分类筛选通讯录 |
| 🗂️ 文件存储 | 头像、朋友圈和时间线媒体永久保存；聊天附件独立存放并定期清理 |
| 🔑 两步验证 (2FA) | Google Authenticator 兼容 TOTP 验证，8 个一次性恢复码，登录时强制验证 |
| 📷 扫码加好友/入群 | 扫一扫二维码添加好友、加入群聊，群二维码可设置有效期（1 周/1 月/3 月） |
| 🏗️ 可自托管 | Docker Compose 部署后端，使用官方原生客户端连接 |
| 🌐 代理设置 | 支持 SOCKS5 / HTTP / HTTPS 代理协议，可在登录页和设置页配置代理服务器地址、端口、用户名和密码，方便受限网络环境下使用 |
| 🛡️ 内容审核 | 用户举报（6 类原因）+ 拉黑用户（即时屏蔽动态/消息）+ 使用条款 EULA |
| 🔧 管理后台 | 内嵌 Web 管理面板（`/admin`，路径可自定义），密码保护，审核举报、删除违规内容、封禁用户，支持 8 种语言 |

---

## 更新日志

完整版本更新记录已迁移至 [changelog.md](changelog.md)。

---

## 会话恢复与消息可靠性

PaperPhonePlus 将“本地账号状态”“实时连接状态”和“消息同步状态”分开处理。WebSocket 打开并不代表可用；客户端只有收到服务端 `auth_ok` 后才进入已连接状态，并通过双向 `ping/pong` 检测 VPN、IP、Wi-Fi/蜂窝切换或系统休眠产生的半死连接。

- Access Token 有效期为 30 分钟，设备 Refresh Token 有效期为 90 天，并在活跃使用时续期。普通 Token 过期会静默刷新，不要求用户重新输入密码。
- 老版本已经登录的设备会在 Token 仍有效时自动升级为新会话。若旧 Token 在升级前已经过期，需要重新登录一次，之后即可使用自动续期。
- 每条消息由客户端生成稳定的 `client_msg_id`。未收到服务端 ACK 的消息保存在本地发件箱，网络恢复后用同一 ID 自动重试，服务端通过唯一约束防止重复入库。
- 每条服务端消息具有单调递增的 `server_seq`。客户端在登录、重连和回到前台后按游标增量同步，因此 APNS/FCM 通知与 WebSocket 实时投递不一致时仍能补齐正文。
- 用户主动退出、管理员撤销设备或账号失效时，服务端设备会话会被撤销；普通断网和 IP 变化不会清除登录状态。

> [!IMPORTANT]
> 升级时必须先部署 server，再发布新版客户端。server 启动会自动新增可靠同步所需的数据库字段并验证迁移结果；迁移不完整时会拒绝启动，避免出现“能连接但消息无法写入”的带病状态。生产升级前请备份 MySQL。

---

## 技术栈
```
后端 (server/)
  Rust (Axum 0.8) — 高性能异步 Web 框架
  sqlx + MySQL 8.0 — 用户/消息持久化
  deadpool-redis + Redis 7 — 在线状态 + 跨节点路由
  aws-sdk-s3 — 仅用于旧 Cloudflare R2 数据的一次性只读迁移
  argon2 + jsonwebtoken 认证

共享前端代码 (client/，不独立部署)
  React 19 + TypeScript + Vite 6
  Zustand 状态管理
  libsodium-wrappers-sumo (WebAssembly, Curve25519 / XSalsa20-Poly1305)
  WebRTC API — 视频/语音通话
  Web Audio API — 实时变声处理（ScriptProcessorNode 音频链）

加密层
  无状态 ECDH + XSalsa20-Poly1305 — 逐消息临时 ECDH 密钥对，前向保密
  本地密钥保护: Web 使用 AES-GCM 包装的 IndexedDB；Android/iOS/Windows/macOS 使用系统安全存储
  身份私钥与 Sender Key 仅在本地保存，不上传服务器
```

---

> 📖 **[详细部署文档 / Deployment Guide](DEPLOY_CN.md)** — 仅后端的 Docker Compose + Nginx 部署，以及原生客户端服务器地址配置。
>
> **重要：不再部署 Web 前端。** `/client` 仅作为 Android、iOS、Windows 和 macOS 客户端共享前端代码；不要部署到 Docker、Vercel 或 Nginx。

### Docker Compose（推荐）
```bash
git clone https://github.com/619dev/Paperphone-plus.git && cd Paperphone-plus
test -e .env || cp server/.env.example .env
# 编辑 DB_PASS / MYSQL_ROOT_PASSWORD / REDIS_PASS / JWT_SECRET / ADMIN_PASSWORD / LIVEKIT_URL / LIVEKIT_API_KEY / LIVEKIT_API_SECRET 等
docker compose config --quiet
docker compose up -d
curl -fsS http://localhost:3000/health
```

### 本地开发（不是 Web 部署）
```bash
(cd server && { test -e .env || cp .env.example .env; })
(cd server && cargo run --release)
npm --prefix client ci && npm --prefix client run dev  # 仅调试共享前端代码
```

---

所有实时音视频通话统一连接自建 LiveKit SFU。必须配置 `LIVEKIT_URL`、
`LIVEKIT_API_KEY` 和 `LIVEKIT_API_SECRET`；客户端不再使用 P2P、Cloudflare TURN
或 Metered TURN。生产环境应为 LiveKit 配置公网地址和可信 TLS，并开放
`7881/tcp` 与 `7882/udp`；复杂受限网络可额外启用 LiveKit 内置 TURN/TLS。

### 通话功能说明
| 类型 | 技术方案 | 适用场景 |
|------|----------|----------|
| 私聊 1:1 视频 | LiveKit SFU | 所有场景 |
| 私聊 1:1 语音 | LiveKit SFU | 所有场景 |
| 群组多人语音/视频 | LiveKit SFU（自适应订阅、动态编码） | 最多 100 人（上线前按带宽和并发开摄像头数压测） |

### 变声功能说明

语音消息、1v1 通话、群组通话均支持实时变声，3 档模式可选：

| 模式 | 倍速 | 效果说明 |
|------|------|----------|
| 🐢 慢速 | 0.8x | 声音变低沉，适合匿名 |
| 🔊 正常 | 1.0x | 原声，无处理 |
| 🐇 快速 | 1.2x | 声音变尖锐，适合趣味聊天 |

**技术实现**：使用 Web Audio API 构建音频处理链（AudioContext → MediaStreamSource → ScriptProcessorNode → MediaStreamDestination），对麦克风采集的音频流进行实时音高/速度调整，处理后的音频流替换原始流发送给对方。

- **语音消息**：录音时选择变声模式，发出的 `.webm` 音频文件已包含变声效果，接收方无法还原原声，实现真正的匿名发送
- **1v1 / 群组通话**：通话中点击变声按钮循环切换模式，通过 `LiveKit LocalAudioTrack.replaceTrack()` 实时替换音频轨道

---

### 文本外观与额外加密

在 **个人信息 > 消息隐私** 中可为本设备的所有聊天启用额外密码。发送时，正文先用额外密码加密并转换为选定的文本外观，然后再进入项目原有的私聊 E2EE（X25519 / ML-KEM-768）或群聊 Sender Key 加密链路。因此它是原有 E2EE 之上的第二层正文保护，而不是替代 E2EE。支持：**与佛论禅、随机中文、易经符号、韩文、埃及象形文字、楔形文字、核心价值观文本、英数字**。

- 额外密码不会上传服务器或自动同步。私聊双方或群内所有成员需要自行约定，并在各自设备上设置相同的额外密码。
- 文本外观不需要一致：外观类型标记会随每条消息携带，接收端会自动识别并还原发送方选择的外观。例如一方使用“与佛论禅”、另一方使用“韩文”，只要额外密码相同，双方仍可正常解密；各自的外观设置只决定自己发出的密文样式。
- 密码不一致时，原有 E2EE 仍会正常完成，消息也能正常收发；但额外保护层无法解开，接收方只会看到文本外观密文，无法查看原文。
- 额外密码至少 8 位，仅在解锁期间驻留内存；本地只保存盐值和密码验证信息。
- 可立即锁定，或选择离开前台 **5 / 15 / 30 / 60 分钟**后自动锁定；未解锁或密码错误时只显示文本外观密文。
- 关闭额外加密时必须重新输入正确密码，即使当前已解锁也不例外。
- 文本外观是原有端对端加密之上的额外保险，**不替代、不绕过也不降级原有 E2EE**。

---

## 原生消息推送

离线消息通知通过三个原生通道发送：

| 通道 | 适用场景 | 配置 |
|------|----------|------|
| FCM (Firebase) | Capacitor 打包的原生 Android App | Firebase 服务账号 JSON |
| ntfy | 国产安卓设备（华为/小米/OPPO/vivo 等无 Google 服务） | 无需配置（默认使用 ntfy.sh 公共服务） |
| APNS | Capacitor 打包的原生 iOS App | Apple .p8 Key 或 Push Relay |

### 配置 FCM（Capacitor 原生 Android App）
1. 在 [Firebase Console](https://console.firebase.google.com) 创建项目并添加 Android 应用
2. 进入 Project Settings → Service accounts → Generate new private key，下载 JSON 文件
3. 从 JSON 文件中提取以下三个字段，填入 `.env`：

```env
FCM_PROJECT_ID=your_firebase_project_id
FCM_CLIENT_EMAIL=firebase-adminsdk-xxx@your-project.iam.gserviceaccount.com
FCM_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----\nMIIEvQ...base64...\n-----END PRIVATE KEY-----\n"
```

> **未配置时**：推送功能静默禁用，不影响其他功能。

> **自建服务器用户**：如果你没有 Firebase 凭据（使用别人发布的 Android App），可以通过 [Push Relay](#push-relay-推送中继) 来实现 FCM 推送。

#### ⚠️ FCM 私钥换行符问题

Firebase 服务账号 JSON 文件中的 `private_key` 字段包含 RSA 私钥，其 PEM 格式要求每 64 个字符有一个**真实换行符**（`\n`）。但在不同部署环境中，换行符的处理方式各不相同，这是 FCM 推送配置中**最常见的失败原因**。

**问题本质**：`from_rsa_pem()` 解析 PEM 格式时，要求私钥中的 `\n` 是**真实的换行符**（ASCII 0x0A），而不是字面上的两个字符 `\` 和 `n`。如果环境变量中的 `\n` 被当作普通字符串存储，PEM 解析会静默失败，导致 FCM 推送完全不工作，且**不会有任何报错日志**。

**服务端已做兼容处理**：`fcm.rs` 会自动将字面量 `\n` 转换为真实换行符，因此以下两种格式都支持：

<details>
<summary><b>格式一：单行（推荐用于 Docker / CI 环境变量）</b></summary>

直接从 JSON 文件中复制 `private_key` 的值（保留 `\n` 转义符），粘贴为一行：

```env
FCM_PRIVATE_KEY=-----BEGIN PRIVATE KEY-----\nMIIEvQIBADANBgkqhkiG9w0BAQE...\n-----END PRIVATE KEY-----\n
```

服务端代码会自动将 `\n` 转换为真实换行符。

</details>

<details>
<summary><b>格式二：多行（适用于 .env 文件或支持多行的平台）</b></summary>

用引号包裹完整的 PEM 内容（每行一个真实换行）：

```env
FCM_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----
MIIEvQIBADANBgkqhkiG9w0BAQE...
...base64 encoded content...
-----END PRIVATE KEY-----
"
```

</details>

**各平台配置指南**：

| 部署平台 | 推荐格式 | 注意事项 |
|----------|----------|----------|
| **Docker / docker-compose** | 单行或多行均可 | YAML 多行用 `\|` 语法；`.env` 文件建议用单行 |
| **Railway / Docker** | 单行（`\n` 转义） | 环境变量输入框通常不支持真实多行 |
| **Linux .env 文件** | 多行（引号包裹） | 确保引号闭合，注意 shell 转义 |

**排查方法**：如果配置了 FCM 环境变量但 Android 仍收不到推送，可检查服务端日志：
- 日志出现 `[FCM] No access token available` → 私钥格式错误（换行符问题）
- 日志出现 `[FCM] ✅ Push sent to user xxx` → FCM 发送成功，问题在客户端
- 无任何 FCM 相关日志 → `FCM_PROJECT_ID` 未配置或 `fcm_tokens` 表中没有该用户的 token

### 配置 ntfy（国产安卓设备无 Google 服务）

对于华为、小米、OPPO、vivo 等无法使用 Google Mobile Services 的国产安卓设备，PaperPhonePlus 支持通过 [ntfy](https://ntfy.sh) 发送推送通知。

**默认配置（零配置即可使用）**：使用 ntfy.sh 公共服务，无需任何额外配置。

**可选配置**（自建 ntfy 服务器时使用）：

```env
NTFY_BASE_URL=https://your-ntfy-server.com
NTFY_TOKEN=your_optional_auth_token
```

**用户使用流程**：
1. 安装 ntfy App（[Google Play](https://play.google.com/store/apps/details?id=io.heckel.ntfy) / [F-Droid](https://f-droid.org/packages/io.heckel.ntfy/) / [直接下载](https://ntfy.sh)）
2. 在 PaperPhonePlus 设置页找到「ntfy 推送」卡片
3. 复制显示的 topic 名称，在 ntfy App 中订阅
4. 点击「注册推送」按钮完成注册

> **安全说明**：ntfy 通知内容为明文（通知标题和摘要），不包含消息原文内容。如需更高安全性，可自建 ntfy 服务器。

### 配置 APNS（Capacitor 原生 iOS App）

APNS (Apple Push Notification Service) 用于向原生 iOS App 发送推送通知。有两种配置方式：

#### 方式 A：直接配置（适用于 App 开发者自己的服务器）

1. 登录 [Apple Developer](https://developer.apple.com/account) → **Certificates, Identifiers & Profiles** → **Keys**
2. 点击 **+** 创建新 Key → 勾选 **Apple Push Notifications service (APNs)** → Register
3. **下载 `.p8` 文件**（⚠️ 只能下载一次！），记录页面上的 **Key ID**
4. 在 Apple Developer 账号页面记录你的 **Team ID**（10 位字母数字）
5. 填入 `.env`：

```env
APNS_TEAM_ID=AB12CD34EF
APNS_KEY_ID=LH4Z9YN3P7
APNS_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----\nMIGTAgEA...（.p8 文件内容）...\n-----END PRIVATE KEY-----"
APNS_BUNDLE_ID=com.yourcompany.paperphoneplus
APNS_SANDBOX=false
```

> `APNS_SANDBOX`：开发/TestFlight 构建设为 `true`，App Store 生产包设为 `false`。

#### 方式 B：通过 Push Relay（适用于自建服务器用户）

如果你使用别人发布的 iOS App（如从 App Store 下载），你没有 App 开发者的 Apple 凭据，无法直接发送 APNS 推送。此时需要通过 **Push Relay（推送中继）** 来实现。

**工作原理：**

```
┌──────────────────────┐       ┌─────────────────────────┐       ┌─────────┐
│  自建服务器            │  HTTP  │  App 开发者的服务器       │  APNS  │  Apple  │
│  (无 Apple 凭据)      │──────→│  (有 .p8 Key + Relay)   │──────→│  ──→ 📱 │
│                      │       │                         │       └─────────┘
│  APNS_RELAY_URL=...  │       │  APNS_TEAM_ID=...       │
│  APNS_RELAY_KEY=...  │       │  APNS_RELAY_SECRET=...  │
└──────────────────────┘       └─────────────────────────┘
```

**步骤 1：App 开发者启用 Relay 端点**

App 开发者在**自己的服务器**上，除了配置 APNS 凭据外，还需设置一个 Relay 密钥：

```env
# App 开发者的服务器 .env（已有 APNS_TEAM_ID 等凭据）
APNS_RELAY_SECRET=生成一个长随机字符串作为共享密钥
```

设置后，服务器会自动在 `POST /api/push-relay/apns` 开启推送中继端点。

**步骤 2：自建用户配置 Relay**

自建服务器用户只需设置两个变量，**无需任何 Apple 凭据**：

```env
# 自建服务器 .env
APNS_RELAY_URL=https://app-developer-server.com
APNS_RELAY_KEY=与开发者约定的共享密钥
```

**工作流程：**
1. 自建服务器收到离线消息 → 查询本地 `apns_tokens` 表获取用户的 iOS 设备 token
2. 将设备 token + 推送标题/内容通过 HTTP POST 发送到 Relay
3. Relay 验证密钥后，使用自己的 APNS 凭据发送到 Apple
4. Relay 返回过期 token 列表，自建服务器自动清理本地数据库

> **优先级**：本地 APNS 凭据 → Push Relay → 跳过（静默）。如果同时配置了本地 APNS 和 Relay，优先使用本地直连。

> **安全说明**：Relay 仅传输推送通知标题和摘要（如「某某发来一条消息」），不包含消息原文。设备 token 本身无法用于读取用户数据。

### Push Relay 推送中继



```
┌──────────────────────┐       ┌─────────────────────────┐       ┌──────────────┐
│  自建服务器            │  HTTP  │  App 开发者的服务器       │       │  推送服务      │
│  (无推送凭据)          │──────→│  (有凭据 + Relay)        │──────→│  Apple/Google │
│  *_RELAY_URL=...     │       │  *_RELAY_SECRET=...     │       └──────────────┘
│  *_RELAY_KEY=...     │       │                         │
└──────────────────────┘       └─────────────────────────┘
```

**App 开发者**在自己的服务器上设置 Relay Secret 以启用中继端点：

```env
# App 开发者的服务器 .env
APNS_RELAY_SECRET=一个长随机字符串
FCM_RELAY_SECRET=一个长随机字符串
```

**自建用户**只需配置指向 Relay 的 URL 和密钥，**无需任何推送服务凭据**：

```env
# 自建服务器 .env
# APNS (iOS 原生推送)
APNS_RELAY_URL=https://app-developer-server.com
APNS_RELAY_KEY=与开发者约定的共享密钥

# FCM (Android 原生推送)
FCM_RELAY_URL=https://app-developer-server.com
FCM_RELAY_KEY=与开发者约定的共享密钥

```

> **优先级**：本地凭据 → Push Relay → 跳过（静默）。如果同时配置了本地凭据和 Relay，优先使用本地直连。

> **安全说明**：Relay 仅传输推送通知标题和摘要（如「某某发来一条消息」），不包含消息原文。

---

## 生产部署（Nginx）

Nginx 只负责反向代理后端 API、管理后台、IM WebSocket 和 LiveKit WebSocket，不提供前端页面。请直接使用 [部署指南](DEPLOY_CN.md) 和 [双域名 Nginx 配置](deploy/nginx/paperphone-plus.conf)。

---

```
paperphoneplus/
├── docker-compose.yml
├── server/                          # Rust (Axum) 后端
│   ├── Cargo.toml
│   ├── Dockerfile
│   ├── .env.example
│   └── src/
│       ├── main.rs                  # Axum 应用入口
│       ├── config.rs                # 环境变量管理
│       ├── db/
│       │   ├── mysql.rs             # MySQL 连接池 (sqlx)
│       │   ├── redis.rs             # Redis 连接池 (deadpool-redis)
│       │   └── schema.sql           # 数据库 schema 与可靠性字段迁移（幂等）
│       ├── auth/
│       │   ├── jwt.rs               # 短期 Access JWT 签名/验证（含 2FA pending token）
│       │   └── middleware.rs        # Axum 鉴权中间件
│       ├── routes/
│       │   ├── auth.rs              # 注册/登录（含 X3DH 公钥上传）
│       │   ├── users.rs             # 用户搜索 / Prekey 下载
│       │   ├── friends.rs           # 好友申请 / 接受
│       │   ├── groups.rs            # 群组管理
│       │   ├── messages.rs          # 消息历史分页与 server_seq 增量同步
│       │   ├── upload.rs            # 本地文件上传（永久区/聊天临时区）
│       │   ├── files.rs             # 安全的本地文件读取
│       │   ├── moments.rs           # 朋友圈（动态/点赞/评论/隐私控制）
│       │   ├── timeline.rs          # 时间线（公开发帖/点赞/评论/匿名）
│       │   ├── calls.rs             # LiveKit 私聊/会议令牌
│       │   ├── push.rs              # 推送订阅管理
│       │   ├── stickers.rs          # Telegram 贴纸包代理（缓存）
│       │   ├── totp.rs              # TOTP 两步验证
│       │   ├── sessions.rs          # 会话管理（多设备登录）
│       │   ├── tags.rs              # 好友标签 CRUD
│       │   ├── report.rs            # 内容举报
│       │   └── admin/               # 管理后台（内嵌 HTML SPA + API）
│       ├── services/
│       │   ├── fcm.rs               # Firebase Cloud Messaging 服务（直连 + Relay）
│       │   ├── ntfy.rs              # ntfy 推送服务（国产安卓）
│       │   └── apns.rs              # APNS 推送服务（iOS 原生 + Relay）
│       └── ws/
│           └── server.rs            # WebSocket 路由（消息/通话信令/已读/推送）
│
└── client/                          # 原生客户端共享的 React + TypeScript 前端代码（不独立部署）
    ├── package.json
    ├── vite.config.ts
    ├── tsconfig.json
    ├── index.html
    └── src/
        ├── main.tsx                 # React 入口
        ├── App.tsx                  # 路由 + 鉴权守卫
        ├── index.css                # Premium 设计系统（暗色/亮色，玻璃拟态）
        ├── vite-env.d.ts
        ├── store/
        │   └── index.ts             # Zustand 全局状态
        ├── api/
        │   ├── http.ts              # HTTP 客户端（自动刷新 Token 与请求重放）
        │   ├── socket.ts            # WebSocket 鉴权、双向心跳、重连与持久化发件箱
        │   └── sync.ts              # server_seq 游标增量同步
        ├── i18n/
        │   ├── index.ts             # 多语言引擎
        │   └── locales/             # zh/en/ja/ko/fr/de/ru/es
        ├── crypto/
        │   ├── ratchet.ts           # ECDH + XSalsa20-Poly1305 加密
        │   ├── browserSecretStore.ts # AES-GCM 包装的 Web 安全存储
        │   └── keystore.ts          # 按账号隔离的本地私钥管理
        ├── hooks/
        │   ├── useAuth.ts
        │   ├── useI18n.ts
        │   └── useSocket.ts
        ├── components/
        │   └── TabBar.tsx           # 底部导航栏
        └── pages/
            ├── Login.tsx            # 登录/注册（含密钥生成、2FA、语言切换）
            ├── Chats.tsx            # 会话列表
            ├── Chat.tsx             # 聊天窗口（消息气泡、输入框）
            ├── Contacts.tsx         # 通讯录（好友/群组/好友请求）
            ├── Discover.tsx         # 发现页
            ├── Profile.tsx          # 设置（深色模式、语言、退出）
            ├── UserProfile.tsx      # 联系人资料页
            ├── GroupInfo.tsx         # 群信息
            ├── Moments.tsx          # 朋友圈（图片网格、点赞、评论）
            └── Timeline.tsx         # 时间线（瀑布流布局）
```

---

## 数据库结构
共 19+ 张表，首次启动自动创建（`CREATE TABLE IF NOT EXISTS`）：

| 表名 | 说明 |
|------|------|
| `users` | 用户信息 + ECDH/OPK 公钥 |
| `prekeys` | X3DH 一次性预密钥池 |
| `friends` | 好友关系（pending/accepted/blocked） |
| `groups` / `group_members` | 群组 + 成员（含免打扰状态） |
| `messages` | 加密消息、客户端幂等 ID、全局同步序号与离线补偿 |
| `moments` | 朋友圈动态（文字 ≤1024 字） |
| `moment_images` | 动态图片（每条最多 9 张） |
| `moment_videos` | 动态视频（封面图+时长，每条最多 1 个，≤10 分钟） |
| `moment_likes` | 点赞（每用户每条唯一） |
| `moment_comments` | 评论（最多 512 字/条） |
| `moment_visibility` | 动态可见性规则 |
| `moment_privacy` | 朋友圈用户级隐私设置（不看/不让看） |
| `fcm_tokens` | FCM 设备令牌（Capacitor Android） |
| `ntfy_subscriptions` | ntfy 推送订阅（国产安卓设备） |
| `apns_tokens` | APNS 设备令牌（Capacitor iOS） |
| `user_totp` | TOTP 两步验证密钥与恢复码 |
| `sessions` | 多设备会话、Refresh Token 哈希、长期凭证有效期与撤销状态 |
| `friend_tags` / `friend_tag_assignments` | 好友标签系统 |
| `federated_contacts` | 跨服好友关系、自动删除期限和设置版本 |
| `federated_private_messages` | 本站保存的跨服私聊密文、签名头和已读时间 |
| `federated_contact_outbox` | 待投递事件和回查凭据 |
| `timeline_posts` | 时间线帖子（文字 ≤2000 字，支持匿名） |
| `timeline_media` | 时间线媒体（图片/视频，每帖最多 50 个） |
| `timeline_likes` | 时间线点赞 |
| `timeline_comments` | 时间线评论（支持匿名） |
| `group_invites` | 群邀请链接（含有效期，用于二维码加群） |
| `reports` | 用户举报记录（举报人、目标、原因、状态） |
| `user_blocks` | 用户拉黑关系 |

---

## 安全模型

私聊使用 X25519 协商密钥，使用 Ed25519 对消息上下文和密文签名。设备分别为收件人和发送者的历史记录加密。跨服首次联系时客户端固定对方公钥，可在聊天设置中通过独立可信渠道比对安全号码。

群聊和跨服私聊的图片、视频、语音消息和文件使用独立的 AES-GCM 密钥加密后再上传。文件密钥随加密消息发送。普通本服私聊的附件沿用原有上传流程。服务器仍需处理账号、路由、时间、投递和已读等元数据。聊天自动删除期限与附件存储期限分开管理。

---

## 环境变量参考
| 变量 | 说明 | 默认值 |
|------|------|--------|
| `PORT` | 服务端口 | `3000` |
| `JWT_SECRET` | JWT 签名密钥（**生产必改**） | dev_secret |
| `DB_HOST` / `DB_PASS` / `DB_NAME` | MySQL 连接配置 | — |
| `REDIS_HOST` / `REDIS_PASS` | Redis 连接配置 | — |
| `UPLOAD_DIR` | 本地文件持久化目录 | `./uploads` |
| `CHAT_FILE_RETENTION_DAYS` | 私聊及群聊附件保留天数；设为 `0` 禁用清理 | `14` |
| `R2_ACCOUNT_ID` 等 `R2_*` | 仅供旧 R2 实例迁移；部署模板不再预置，迁移时需手动传入，完成后删除 | — |
| `LIVEKIT_URL` | 所有音视频通话使用的 LiveKit 公网 WebSocket 地址 | — |
| `LIVEKIT_API_KEY` | 服务端与 LiveKit 共享的 API Key | — |
| `LIVEKIT_API_SECRET` | 服务端与 LiveKit 共享的 API Secret | — |
| `FCM_PROJECT_ID` | Firebase 项目 ID（可选，Capacitor Android） | — |
| `FCM_CLIENT_EMAIL` | Firebase 服务账号邮箱（可选） | — |
| `FCM_PRIVATE_KEY` | Firebase 服务账号私钥（可选，支持 `\n` 转义和真实换行两种格式，详见[FCM 配置说明](#配置-fcmcapacitor-原生-android-app)） | — |
| `FCM_RELAY_SECRET` | FCM 推送中继密钥（可选，在 Relay 主机上设置以启用中继端点） | — |
| `FCM_RELAY_URL` | FCM 推送中继 URL（可选，自建服务器指向 Relay 主机） | — |
| `FCM_RELAY_KEY` | FCM 推送中继认证密钥（可选，与 Relay 主机的 `FCM_RELAY_SECRET` 一致） | — |
| `NTFY_BASE_URL` | ntfy 服务器地址（可选，默认使用 ntfy.sh 公共服务） | `https://ntfy.sh` |
| `NTFY_TOKEN` | ntfy 认证 Token（可选，自建服务器时使用） | — |
| `APNS_TEAM_ID` | Apple Developer Team ID（可选，iOS 原生推送） | — |
| `APNS_KEY_ID` | APNS 认证密钥 ID（可选） | — |
| `APNS_PRIVATE_KEY` | APNS .p8 私钥内容（可选，支持 `\n` 转义） | — |
| `APNS_BUNDLE_ID` | iOS App Bundle Identifier（可选） | — |
| `APNS_SANDBOX` | APNS 沙盒模式（可选，开发/TestFlight 用 `true`） | `false` |
| `APNS_RELAY_SECRET` | 推送中继密钥（可选，在 Relay 主机上设置以启用中继端点） | — |
| `APNS_RELAY_URL` | 推送中继 URL（可选，自建服务器指向 Relay 主机） | — |
| `APNS_RELAY_KEY` | 推送中继认证密钥（可选，与 Relay 主机的 `APNS_RELAY_SECRET` 一致） | — |
| `TELEGRAM_BOT_TOKEN` | Telegram Bot Token（可选，贴纸包代理） | — |
| `STICKER_PACKS` | 自定义贴纸包列表（可选，逗号分隔 `包名:显示名`） | 内置 13 个默认包 |
| `ADMIN_PATH` | 管理后台 URL 路径 | `/admin` |
| `ADMIN_PASSWORD` | 管理后台访问密码（**生产必改**） | `admin123` |

---

## 官方推送中继服务

自建服务器用户可使用以下官方推送中继，无需自行配置推送凭据即可让 iOS/Android 用户收到推送通知：

```env
# 2026-05-18
APNS_RELAY_URL=https://619.chat
APNS_RELAY_KEY=EzmpqftbsENaRUO6BTABxLV96q7RuEDyokXJr1DWdDjL54cLg7yXVUQqydCQvxrX
FCM_RELAY_URL=https://619.chat
FCM_RELAY_KEY=EzmpqftbsENaRUO6BTABxLV96q7RuEDyokXJr1DWdDjL54cLg7yXVUQqydCQvxrX
```

将以上内容添加到自建服务器的 `.env` 文件中即可。

---
如果这个项目对你有用的话，请我喝罐可乐吧。
<br>
<img width=30% height=30% src="请我喝可乐.jpg" alt="qrcode">
<br>
Telegram群组：https://t.me/+vHJtvWJY_gEyMTUx

---

## 开源协议
本项目基于 [GNU Affero General Public License v3.0 (AGPL-3.0)](LICENSE) 开源。

简而言之：
- ✅ 个人和企业均可自由部署和使用
- ✅ 允许修改代码
- ⚠️ 修改后通过网络提供服务时，必须公开修改后的源代码
- ⚠️ 衍生作品必须使用相同协议
