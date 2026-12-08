# LiveKit 音视频通话部署

1:1 私聊语音/视频和群会议均使用 LiveKit SFU。每个客户端只向 SFU 发布一路媒体；
群会议使用 simulcast/dynacast 和可见画面订阅来支持 100 人房间。

## 本地开发

```bash
docker compose up -d
```

本地默认地址为 `ws://localhost:7880`，默认密钥仅用于开发。

## 生产环境

必须设置以下环境变量，并保证服务端和 LiveKit 使用完全相同的 key/secret：

```text
LIVEKIT_URL=wss://meeting.example.com
LIVEKIT_API_KEY=<随机 API key>
LIVEKIT_API_SECRET=<至少 32 字节随机 secret>
```

- 给 `meeting.example.com` 配置可信 TLS 证书；客户端必须使用可信 TLS，不能连接 `ws://`。
- 对外开放 TCP 7881 和 UDP 7882；7880 应放在支持 WebSocket 的 HTTPS 反向代理后。
- `rtc.use_external_ip` 已开启，主机必须具有可达公网 IP。复杂企业网络建议额外配置 TURN/TLS。
- 100 人会议的实际容量取决于并发开麦/开摄像头数、出口带宽和 CPU。正式上线前应使用目标码率和设备模型进行压测。
- 生产环境不要使用仓库中的默认密钥。

仓库提供了可直接修改的双域名 Nginx 配置：
[`deploy/nginx/paperphone-plus.conf`](deploy/nginx/paperphone-plus.conf)。将
`api.example.com`、`meeting.example.com` 和证书路径替换为实际值后启用。Nginx 只代理
HTTPS/WebSocket；LiveKit 的 TCP 7881 和 UDP 7882 必须在主机及云防火墙中直接开放。

私聊令牌接口只允许已接受的好友进入唯一私聊房间，令牌有效期为 1 小时。群会议令牌
只允许群成员进入对应房间，群主获得主席权限，令牌有效期为 6 小时。

## 2.6.6 公用前端说明

用户和群头像现使用客户端持久缓存；页面刷新或网络恢复时更新。实时音视频通话仍直接使用 LiveKit 媒体流，不写入媒体文件缓存。本次更新不改变 LiveKit 配置或部署步骤。

## 2.6.7 共用前端与服务端升级

此次版本包含账号删除策略。升级 PaperPhonePlus 服务端时会自动应用 MySQL 补丁，并在启动后开始清理超过期限的账号。请在升级前备份 MySQL，并核对默认 1 年的规则。会议客户端随共用前端更新，在「个人资料 → 账号删除」提供期限设置和立即删除入口。LiveKit 的配置继续使用上文的部署步骤。[账号删除升级说明](DEPLOY_CN.md#267-账号删除升级)

2.6.7 的共用登录页也提供双因素验证找回密码。已启用双因素验证的账号可用验证器应用重置密码，成功后原有 PaperPhonePlus 设备会话退出登录。随服务端启动补丁升级数据库后即可使用该入口。

## 2.6.8 通话界面图标

共享前端的语音速度按钮使用 Lucide 图标。部署新版前端即可更新通话界面，继续使用现有的 LiveKit 配置。

## 2.7.0 跨服时间线升级

2.7.0 的联邦范围为只读公开时间线，私聊语音、视频通话和群会议继续在本服运行。使用新版 Nginx 示例时保留现有 LiveKit 反向代理和媒体端口设置，同时部署新版服务端和前端。跨服时间线使用 PaperPhonePlus API 域名及 HTTPS，LiveKit 继续使用原会议域名。[服务端升级说明](DEPLOY_CN.md#272-跨服时间线)

## 2.7.2 跨服入群与本服通话

外服好友接受邀请或扫群主二维码后，可以进入同一个群聊，收发加密文字和媒体消息。跨服成员列在统一的群成员名单中。LiveKit 群语音和视频仅向群归属服的本服成员签发令牌，私聊通话仅限本服好友。升级两台实例时同时更新服务端、客户端与 Nginx。 [跨服部署说明](DEPLOY_CN.md#跨服好友与群聊)
