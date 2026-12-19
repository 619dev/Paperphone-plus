🌐 **다른 언어:** [中文](README.md) · [English](README_EN.md) · [日本語](README_JA.md) · [Français](README_FR.md) · [Deutsch](README_DE.md) · [Русский](README_RU.md) · [Español](README_ES.md)

WeChat 스타일의 종단간 암호화 메신저. 무상태 ECDH + XSalsa20-Poly1305 메시지별 암호화, 실시간 영상 통화, 서버 로컬 영구 파일 저장소, 다국어 지원 및 Android, iOS, Windows, macOS 네이티브 클라이언트를 지원합니다.

[![Rust](https://img.shields.io/badge/Rust-stable-orange)](#) [![React](https://img.shields.io/badge/React-19-blue)](#) [![TypeScript](https://img.shields.io/badge/TypeScript-5.7-blue)](#) [![MySQL](https://img.shields.io/badge/MySQL-8.0-blue)](#) [![Redis](https://img.shields.io/badge/Redis-7.x-red)](#) [![WebRTC](https://img.shields.io/badge/WebRTC-LiveKit%20SFU-orange)](#) [![License: AGPL v3](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](LICENSE)


[![Version](https://img.shields.io/badge/버전-2.8.4-orange)](client/package.json) [![Server](https://img.shields.io/badge/Server-2.8.5-blue)](server/Cargo.toml)

**서버 2.8.5** 관리자는 사용자 목록에서 한 계정의 키를 재설정할 수 있습니다. 이번 변경이 포함된 앱을 설치하고 신뢰하는 기기 한 대에서 로그인한 후 친구를 다시 인증하세요. 이전 암호문은 복구되지 않을 수 있습니다. [↗](DEPLOY_EN.md)

**2.8.4** 같은 서버의 음성 및 영상 통화와 그룹 회의에는 종단 간 암호화가 필수입니다. 클라이언트와 서버를 함께 업데이트하세요. 암호화할 수 없으면 통화가 종료됩니다. [LiveKit](MEETING_DEPLOYMENT.md)

**2.8.3** 연락처에서 다른 서버 친구의 이름이나 채팅 제목을 누르면 프로필 사진, 닉네임, 전체 주소와 접속 상태가 표시됩니다. 메모 편집, 메시지 전송, 신원 확인, 안전 번호 비교, 친구 삭제를 지원합니다. 통화 버튼은 표시되지 않습니다. 양쪽 서버와 앱을 2.8.3으로 업데이트하세요. 메모는 내 서버에만 저장되며 상대방에게 전송되지 않습니다. 모멘트는 같은 서버의 친구끼리만 볼 수 있습니다.

**2.8.2** 다른 서버의 친구와도 같은 채팅 화면에서 인용 답장, 일괄 다운로드, 스티커, 사진, 동영상, 음성 메시지 및 파일 전송을 이용할 수 있습니다. 채팅 중에는 하단 탭이 숨겨집니다. 음성 및 영상 통화는 같은 서버에서만 가능합니다. 읽음 확인, 입력 중 표시 및 자동 삭제 기간 동기화를 사용하려면 양쪽 앱과 서버를 2.8.2로 업데이트하세요. 암호화된 첨부 파일은 각각 최대 64 MiB입니다.

<details>
<summary>2.6.7–2.8.0</summary>

**2.8.0**은 로컬 타임라인 동영상을 다시 검사해 누락된 표지를 채우고 검은 표지를 제거합니다. 서버와 클라이언트가 뒤쪽 구간을 탐색하며, 쓸 수 있는 화면이 없으면 기본 동영상 표시가 나타납니다.

**서버 2.7.9**는 누락된 동영상 표지를 채우고 검은 표지를 교체합니다. 첫 화면이 검으면 뒤쪽 구간에서 무작위로 화면을 추출하고, 필요하면 제한 시간 동안 순서대로 탐색합니다.

**서버 2.7.8**은 관리자 패널에 타임라인 관리를 추가합니다. 로컬에 저장된 동영상의 누락된 표지를 채우고 기존 로컬 게시물 전체의 연합 타임라인 공개를 허용하거나 금지할 수 있습니다. 관리자 패널은 8개 언어를 지원합니다. 공유하려면 서버 전체의 연합 게시 설정을 활성화해야 합니다.

**클라이언트 2.7.8**은 서버가 허용할 때 새 게시물의 연합 타임라인 공개 옵션을 기본으로 선택합니다. 이 서버에만 게시하려면 선택을 해제하세요. 텍스트 모양이 활성화되어 있고 잠겨 있으면 프로필의 메시지 개인정보 보호 항목에 빨간 테두리가 표시됩니다. 안내를 닫거나 다시 표시하지 않도록 설정할 수 있습니다.

**2.7.7** 게시물에서 돌아오면 타임라인의 원래 위치가 유지됩니다. 동영상은 게시물을 열 때 다운로드합니다. 목록과 상세 정보는 5분간 캐시를 사용하며 언제든 직접 새로고침할 수 있습니다. 다시 연결해도 저장된 미디어를 재사용합니다. 앱 시작 시 비밀번호를 묻지 않습니다. 텍스트 모양 잠금은 ‘메시지 개인정보 보호’에서 해제하세요.

**2.7.2** 관리 화면에서 활성화한 타임라인 서버가 클라이언트에 자동으로 표시됩니다. 연락처에서 `bob1@example.com`을 검색해 친구 요청을 보내고, 수락되면 종단 간 암호화된 개인 문자 메시지를 주고받을 수 있습니다. 그룹 소유자는 다른 서버의 친구를 초대하거나 서버 간 QR 코드를 만들 수 있습니다. 기존 그룹 채팅과 최대 2,000명의 공용 구성원 목록을 사용합니다. 그룹 이미지, 동영상, 음성 메시지, 파일은 업로드 전에 암호화됩니다. 음성·영상 통화는 같은 서버의 구성원만 이용할 수 있습니다. [영문 배포 안내](DEPLOY_EN.md#federated-friends-and-groups)

**2.6.8** 공용 프런트엔드에서 상호 신원 확인, 그룹 메시지 상태, 통화, QR 코드 스캔 및 설정에 Lucide 아이콘을 사용합니다. 채팅에서는 이모지, 최근 사용한 이모지, 스티커를 계속 사용할 수 있습니다.

**2.6.7**: 프로필 → 계정 삭제 설정에서 3개월, 6개월, 1년, 2년 또는 3년 동안 로그인하지 않으면 계정이 자동으로 삭제되도록 설정할 수 있습니다. 기본값은 1년이며 로그인에 성공할 때마다 기간이 다시 시작됩니다. 같은 화면에서 비밀번호를 확인해 계정을 즉시 삭제할 수도 있습니다.

로그인 화면의 ‘비밀번호를 잊으셨나요?’에서 사용자 이름과 인증 앱의 6자리 코드로 새 비밀번호를 설정할 수 있습니다. 2단계 인증을 미리 활성화한 계정만 복구할 수 있으며, 재설정하면 기존 기기에서 로그아웃됩니다.

</details>

[![Google Play](https://img.shields.io/badge/Google%20Play-다운로드-green?logo=google-play)](https://play.google.com/store/apps/details?id=com.fm619.paperphoneplus)
[![F-Droid](https://img.shields.io/badge/F--Droid-다운로드-1976D2?logo=f-droid)](https://f-droid.org/zh_Hans/packages/com.fm619.paperphoneplus/)
[![App Store](https://img.shields.io/badge/App%20Store-다운로드-blue?logo=apple)](https://apps.apple.com/us/app/paperphoneplus/id6769265178)
[![Windows](https://img.shields.io/badge/Windows-다운로드-blue?logo=windows)](https://github.com/619dev/ppp-win/releases)
[![Mac](https://img.shields.io/badge/Mac-다운로드-black?logo=apple)](https://github.com/619dev/ppp-mac/releases)

---

<details>
<summary>📸 스크린샷 (클릭하여 확장)</summary>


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

## 기능
| 기능 | 설명 |
|------|------|
| 🔐 종단간 암호화 | 개인 메시지는 X25519 키 교환과 Ed25519 서명을 사용합니다. 신뢰할 수 있는 경로로 안전 번호를 비교하세요. |
| 🗝️ 제로 지식 암호화 | 암호화된 대화의 경우 서버는 암호문을 저장하지만, 계정·연락처/그룹·라우팅·푸시에 필요한 메타데이터는 처리합니다. 식별 개인 키와 Sender Key는 로컬에만 저장되며, Web은 AES-GCM으로 래핑한 IndexedDB를, Android·iOS·Windows·macOS는 OS 보안 저장소를 사용합니다 |
| 🎭 텍스트 모양과 추가 암호화 | 프로필 > 메시지 개인정보에서 이 기기의 모든 채팅에 추가 비밀번호를 설정하고 8가지 텍스트 모양으로 본문을 표시합니다. 수동 잠금과 자동 잠금 지원 |
| 📹 영상 및 음성 통화 | 1:1 통화와 회의 모두 LiveKit SFU 사용 (최대 100명), 전체 음소거 및 강의 모드 |
| 🎙️ 음성 변조 | 음성 메시지, 1:1 통화, 그룹 통화에서 실시간 음성 효과 — 3가지 모드 (0.8x 저음 / 1.0x 일반 / 1.2x 고음), Web Audio API 기반 |
| 📱 세션 유지 | 30분 Access Token과 자동 연장되는 90일 기기 Refresh Session. 네트워크/IP/VPN/프록시 변경 후에도 비밀번호 없이 자동 복구 |
| 📨 신뢰성 있는 메시지 동기화 | 양방향 하트비트, 반개방 연결 감지, 영구 보낼 편지함, 멱등 메시지 ID 및 서버 시퀀스 커서 기반 누락 복구 |
| 📴 오프라인 접근 | 계정별로 연락처, 그룹, 대화당 최대 2,000개 메시지, 모먼트, 타임라인 및 미디어를 캐시하며 오프라인 전송은 자동 재시도 |
| 🔎 Unicode 친구 검색 | IME 조합 보호, NFC 정규화 및 UTF-8 쿼리 인코딩으로 중국어 사용자 이름과 별명을 안정적으로 검색 |
| 👥 그룹 채팅 | 최대 2,000명. Sender Key 암호화와 메시지 서명을 사용하며 멤버가 바뀌면 키도 교체합니다. |
| 👫 친구 시스템 | 친구 요청 시 최대 512자 메시지와 함께 승인 필요; 사용자 지정 별명; 다중 태그 분류 |
| ⏱️ 메시지 자동 삭제 | 5단계 (없음 / 1일 / 3일 / 1주일 / 1개월), DM에서는 양쪽 모두 설정 가능, 그룹에서는 소유자만 설정 가능 |
| 🔔 Native push notifications | FCM + ntfy + APNS for Android and iOS clients |
| 🌐 다국어 지원 | 중국어, 영어, 일본어, 한국어, 프랑스어, 독일어, 러시아어, 스페인어 — 자동 감지 + 수동 전환 |
| 📱 iOS 네이티브 클라이언트 | 자체 호스팅 백엔드에 연결 |
| 📱 Android 네이티브 앱 | [Google Play](https://play.google.com/store/apps/details?id=com.fm619.paperphoneplus)과 [F-Droid](https://f-droid.org/zh_Hans/packages/com.fm619.paperphoneplus/)에서 다운로드 가능, FCM 푸시 알림 지원 |
| 📱 iOS 네이티브 앱 | [App Store](https://apps.apple.com/us/app/paperphoneplus/id6769265178)에서 다운로드 가능, APNS 푸시 알림 지원 |
| 🖥️ Windows 데스크톱 클라이언트 | Windows 네이티브 데스크톱 앱, [여기에서 다운로드](https://github.com/619dev/ppp-win/releases) |
| 🍎 Mac 데스크톱 클라이언트 | Mac 네이티브 데스크톱 앱, [여기에서 다운로드](https://github.com/619dev/ppp-mac/releases) |
| 💬 리치 메시지 | 텍스트, 이미지, 영상, 문서 파일, 음성 메시지, 200+ 이모지, Telegram 스티커 팩, 수신 확인, 입력 중 표시 |
| 📤 파일 업로드 | 파일당 최대 500MB, 프로필/소셜 미디어 영구 보관 및 채팅 첨부 만료 보관 |
| 🌐 모먼트 | WeChat 스타일 소셜 피드: 텍스트 + 최대 9장 사진 또는 1개 영상 (≤ 10분), 좋아요, 댓글, 태그 기반 공개 범위 설정 |
| 👤 사용자 프로필 | 연락처 프로필 페이지, 양방향 모먼트 개인정보 제어 |
| 📰 타임라인 | 샤오홍슈 스타일 공개 피드 — 2열 매거진 레이아웃, 익명 게시, 좋아요 및 댓글 |
| 🏷️ 친구 태그 | 친구에게 여러 태그 할당 (12색 팔레트), 태그별 연락처 필터링 |
| 🗂️ 로컬 파일 저장소 | 영구 및 임시 디렉터리가 분리된 영구 볼륨 |
| 🔑 2단계 인증 (2FA) | Google Authenticator 호환 TOTP, 8개 복구 코드, 로그인 시 적용 |
| 📷 QR 코드 스캔 및 공유 | QR 코드로 친구 추가 또는 그룹 참여, 만료 기간 설정 가능 |
| 🏗️ Self-hosting | Deploy the backend with Docker Compose; connect using an official native client |
| 🌐 프록시 설정 | SOCKS5 / HTTP / HTTPS 프록시 지원 — 로그인 및 설정 페이지에서 서버 주소, 포트, 사용자 이름, 비밀번호 설정 가능 |
| 🛡️ 콘텐츠 관리 | 사용자 신고 (6가지 카테고리) + 사용자 차단 (게시물/메시지 즉시 숨김) + 이용약관 (EULA) |
| 🔧 관리자 패널 | 내장 웹 관리 대시보드 (`/admin`, 경로 변경 가능), 비밀번호 보호, 신고 검토, 콘텐츠 삭제, 사용자 차단 — 8개 언어 지원 |

---

## 변경 기록

전체 버전 업데이트 기록은 [changelog.md](changelog.md)로 이동했습니다.

---

## 세션 복구와 메시지 신뢰성

PaperPhonePlus는 로컬 계정 상태, 실시간 연결 상태, 메시지 동기화 상태를 분리하여 처리합니다. WebSocket이 열려 있어도 서버의 `auth_ok`를 받기 전에는 사용 가능한 연결로 간주하지 않습니다. 양방향 `ping/pong`으로 VPN/IP 변경, Wi-Fi/모바일 전환, 앱 일시 중단으로 생기는 반개방 연결을 감지합니다.

- Access Token은 30분 동안 유효합니다. 기기 Refresh Token은 90일 동안 유효하며 활발히 사용하는 동안 연장되어 비밀번호 재입력 없이 갱신됩니다.
- 이전 버전에서 이미 로그인한 기기는 기존 Token이 유효한 동안 자동 업그레이드됩니다. 이미 만료된 경우에만 마지막으로 한 번 직접 로그인해야 합니다.
- 모든 발신 메시지에는 안정적인 `client_msg_id`가 있습니다. 서버 ACK를 받지 못한 메시지는 영구 로컬 보낼 편지함에 남아 같은 ID로 재전송되며, 서버 고유 제약 조건이 중복 저장을 방지합니다.
- 저장된 메시지에는 단조 증가하는 `server_seq`가 있습니다. 인증, 재연결, 포그라운드 복귀 후 커서 기반으로 누락된 메시지를 동기화합니다.
- 명시적 로그아웃과 기기 취소는 장기 서버 세션을 무효화합니다. 일반적인 전송 오류와 IP 변경은 로그인 상태를 유지합니다.

> [!IMPORTANT]
> 업그레이드 시 server를 먼저 배포하고 client를 나중에 배포하세요. server는 신뢰성 DB 마이그레이션을 자동 적용·검증하며 필수 열이 없으면 시작하지 않습니다. 프로덕션 업그레이드 전에 MySQL을 백업하세요.

---

## 기술 스택
```
백엔드 (server/)
  Rust (Axum 0.8) — 고성능 비동기 웹 프레임워크
  sqlx + MySQL 8.0 — 사용자/메시지 영속화
  deadpool-redis + Redis 7 — 온라인 상태 + 크로스 노드 라우팅
  aws-sdk-s3 — 기존 Cloudflare R2 데이터의 읽기 전용 마이그레이션에만 사용
  argon2 + jsonwebtoken 인증

Shared frontend source (client/, not deployed independently)
  React 19 + TypeScript + Vite 6
  Zustand 상태 관리
  libsodium-wrappers-sumo (WebAssembly — Curve25519 / XSalsa20-Poly1305)
  WebRTC API — 영상/음성 통화
  Web Audio API — 실시간 음성 변조 (ScriptProcessorNode 오디오 체인)

암호화 레이어
  무상태 ECDH + XSalsa20-Poly1305 — 메시지별 임시 키페어 생성
  로컬 키 보호: Web은 AES-GCM으로 래핑한 IndexedDB, Android/iOS/Windows/macOS는 OS 보안 저장소 사용
  식별 개인 키와 Sender Key는 로컬에 저장되며 서버로 전송되지 않습니다
```

---

> 📖 **[Deployment Guide](DEPLOY_EN.md)** — backend-only Docker Compose + Nginx instructions, plus native-client server address configuration.
>
> **Important: the Web frontend is no longer deployed.** `/client` is shared frontend source for Android, iOS, Windows, and macOS. Do not deploy it to Docker, Vercel, or Nginx.

### Docker Compose (recommended)
```bash
git clone https://github.com/619dev/Paperphone-plus.git && cd Paperphone-plus
test -e .env || cp server/.env.example .env
# Edit DB_PASS / MYSQL_ROOT_PASSWORD / REDIS_PASS / JWT_SECRET / ADMIN_PASSWORD / LIVEKIT_URL / LIVEKIT_API_KEY / LIVEKIT_API_SECRET, then:
docker compose config --quiet
docker compose up -d
curl -fsS http://localhost:3000/health
```

### Local development (not a Web deployment)
```bash
(cd server && { test -e .env || cp .env.example .env; })
(cd server && cargo run --release)
npm --prefix client ci && npm --prefix client run dev  # shared frontend source only
```

---

## 음성 변조

음성 메시지, 1:1 통화, 그룹 통화 모두 실시간 음성 변조를 지원하며 3가지 모드를 선택할 수 있습니다:

| 모드 | 속도 | 효과 |
|------|------|------|
| 🐢 느리게 | 0.8x | 더 깊고 낮은 음성 — 익명성에 적합 |
| 🔊 일반 | 1.0x | 원래 음성, 처리 없음 |
| 🐇 빠르게 | 1.2x | 더 높은 음성 — 재미있고 장난스러운 효과 |

**작동 원리**: Web Audio API를 사용하여 오디오 처리 체인 (AudioContext → MediaStreamSource → ScriptProcessorNode → MediaStreamDestination)을 구축하고 마이크 입력의 피치/속도를 실시간으로 조정합니다.

- **음성 메시지**: 녹음 중 음성 모드를 선택합니다. 내보내진 `.webm` 파일에는 이미 음성 효과가 포함되어 있어 수신자가 원래 음성을 복원할 수 없으며, 진정한 익명 메시지가 가능합니다
- **1:1 / 그룹 통화**: 통화 중 음성 변조 버튼을 탭하여 모드를 순환합니다. 처리된 오디오 트랙이 `LiveKit LocalAudioTrack.replaceTrack()`을 통해 원래 트랙을 대체합니다

> 서버 측 설정이 필요 없습니다. 음성 변조는 전적으로 클라이언트 측에서 실행됩니다.

---

## 텍스트 모양과 추가 암호화

**프로필 > 메시지 개인정보**에서 이 기기의 모든 채팅에 추가 비밀번호를 사용할 수 있습니다. 전송 전에 본문을 추가로 암호화해 텍스트 모양으로 변환한 뒤, 기존 개인 채팅 E2EE(X25519 / ML-KEM-768) 또는 그룹 Sender Key 암호화로 다시 보호합니다. 즉 기존 E2EE 위의 두 번째 본문 보호 계층입니다. 외관은 **불교식 텍스트, 무작위 중국어, 주역 기호, 한글, 이집트 상형문자, 설형문자, 핵심 가치 텍스트, 영숫자** 중에서 선택합니다.

- 비밀번호는 업로드되거나 자동 동기화되지 않습니다. 개인 채팅 양쪽 또는 그룹의 모든 멤버가 같은 추가 비밀번호를 각자 설정해야 합니다.
- 텍스트 모양은 서로 같을 필요가 없습니다. 각 메시지에 모양 식별자가 포함되므로 수신 측에서 발신자가 선택한 모양을 자동으로 인식하고 복원합니다. 예를 들어 한쪽은 불교식 텍스트, 다른 쪽은 한글 모양을 사용해도 추가 비밀번호만 같으면 양쪽 모두 정상적으로 복호화할 수 있습니다. 각자의 설정은 자신이 보내는 암호문의 모양만 결정합니다.
- 비밀번호가 다르면 E2EE와 메시지 전송은 정상 작동하지만 텍스트 모양 암호문만 보이고 원문은 읽을 수 없습니다.
- 비밀번호는 8자 이상이며 잠금 해제 중에만 메모리에 유지됩니다. 로컬에는 salt와 비밀번호 검증 정보만 저장됩니다.
- 즉시 잠그거나 포그라운드를 벗어난 뒤 **5 / 15 / 30 / 60분** 후 자동으로 잠글 수 있습니다. 잠김 상태에서는 스타일된 암호문만 표시됩니다.
- 추가 암호화를 끄려면 현재 잠금 해제되어 있어도 올바른 비밀번호를 다시 입력해야 합니다.
- 텍스트 모양은 기존 E2EE 위의 추가 보험이며 **E2EE를 대체·우회·다운그레이드하지 않습니다**.

---

## 환경 변수
| 변수 | 설명 | 기본값 |
|------|------|--------|
| `PORT` | 서버 포트 | `3000` |
| `JWT_SECRET` | JWT 서명 키 (**프로덕션에서 반드시 변경하세요**) | dev_secret |
| `DB_HOST` / `DB_PASS` / `DB_NAME` | MySQL 연결 정보 | — |
| `REDIS_HOST` / `REDIS_PASS` | Redis 연결 정보 | — |
| `UPLOAD_DIR` | 로컬 영구 파일 디렉터리 | `./uploads` |
| `CHAT_FILE_RETENTION_DAYS` | 채팅 첨부 보존 기간, `0`은 정리 비활성화 | `14` |
| `R2_*` | 기존 R2 마이그레이션 전용. 배포 템플릿에는 더 이상 포함되지 않으므로 마이그레이션 중 수동 설정 후 완료하면 제거 | — |
| `LIVEKIT_URL` | 모든 통화에 사용하는 공개 LiveKit WebSocket URL | — |
| `LIVEKIT_API_KEY` | 서버와 LiveKit이 공유하는 API Key | — |
| `LIVEKIT_API_SECRET` | 서버와 LiveKit이 공유하는 API Secret | — |
| `FCM_PROJECT_ID` | Firebase 프로젝트 ID (선택 사항, Capacitor Android) | — |
| `FCM_CLIENT_EMAIL` | Firebase 서비스 계정 이메일 (선택 사항) | — |
| `FCM_PRIVATE_KEY` | Firebase 서비스 계정 개인 키 (선택 사항, `\n` 이스케이프 및 실제 줄바꿈 모두 지원; 아래 참조) | — |
| `FCM_RELAY_SECRET` | FCM 푸시 릴레이 시크릿 (선택 사항, 릴레이 호스트에 설정하여 엔드포인트 활성화) | — |
| `FCM_RELAY_URL` | FCM 푸시 릴레이 URL (선택 사항, 셀프 호스팅 서버에서 릴레이 호스트로 연결) | — |
| `FCM_RELAY_KEY` | FCM 푸시 릴레이 인증 키 (선택 사항, 릴레이 호스트의 `FCM_RELAY_SECRET`과 일치해야 합니다) | — |
| `NTFY_BASE_URL` | ntfy 서버 URL (선택 사항, 기본적으로 공개 ntfy.sh 사용) | `https://ntfy.sh` |
| `NTFY_TOKEN` | ntfy 인증 토큰 (선택 사항, 셀프 호스팅 서버용) | — |
| `APNS_TEAM_ID` | Apple Developer Team ID (선택 사항, iOS 네이티브 푸시) | — |
| `APNS_KEY_ID` | APNS 인증 키 ID (선택 사항) | — |
| `APNS_PRIVATE_KEY` | APNS .p8 개인 키 내용 (선택 사항, `\n` 이스케이프 지원) | — |
| `APNS_BUNDLE_ID` | iOS 앱 Bundle Identifier (선택 사항) | — |
| `APNS_SANDBOX` | APNS 샌드박스 모드 (선택 사항, 개발/TestFlight용 `true`) | `false` |
| `APNS_RELAY_SECRET` | 푸시 릴레이 시크릿 (선택 사항, 릴레이 호스트에 설정하여 엔드포인트 활성화) | — |
| `APNS_RELAY_URL` | 푸시 릴레이 URL (선택 사항, 셀프 호스팅 서버에서 릴레이 호스트로 연결) | — |
| `APNS_RELAY_KEY` | 푸시 릴레이 인증 키 (선택 사항, 릴레이 호스트의 `APNS_RELAY_SECRET`과 일치해야 합니다) | — |
| `TELEGRAM_BOT_TOKEN` | Telegram Bot Token (선택 사항) | — |
| `STICKER_PACKS` | 커스텀 스티커 팩 (선택 사항, `name:label`) | 기본 12개 내장 |
| `ADMIN_PATH` | 관리자 패널 URL 경로 | `/admin` |
| `ADMIN_PASSWORD` | 관리자 패널 비밀번호 (**프로덕션에서 반드시 변경하세요**) | `admin123` |

### FCM 개인 키 줄바꿈 처리

Firebase 서비스 계정 JSON의 `private_key` 필드에는 PEM 형식의 RSA 개인 키가 포함되어 있으며, 각 64자 줄 사이에 **실제 줄바꿈 문자** (`\n`, ASCII 0x0A)가 필요합니다. 그러나 많은 배포 플랫폼 (Railway, Docker)은 환경 변수를 단일 행 문자열로 저장하여 `\n`을 리터럴 두 문자 시퀀스 `\` + `n`으로 변환합니다.

**이것이 FCM 푸시 알림 실패의 가장 흔한 원인입니다** — PEM 파서가 조용히 실패하고 푸시 알림이 전송되지 않으며, 오류 로그도 남지 않습니다.

**서버가 이를 자동으로 처리합니다**: `fcm.rs`가 리터럴 `\n` 시퀀스를 파싱 전에 실제 줄바꿈으로 정규화합니다. 두 가지 형식 모두 작동합니다:

- **단일 행 (클라우드 플랫폼 권장)**: JSON 파일의 `private_key` 값을 `\n` 이스케이프와 함께 그대로 붙여넣으세요:
  ```
  FCM_PRIVATE_KEY=-----BEGIN PRIVATE KEY-----\nMIIEvQ...\n-----END PRIVATE KEY-----\n
  ```

- **여러 행 (.env 파일용)**: 전체 PEM 내용을 따옴표로 감싸고 실제 줄바꿈을 사용하세요:
  ```
  FCM_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----
  MIIEvQ...
  -----END PRIVATE KEY-----"
  ```

| 플랫폼 | 권장 형식 | 비고 |
|--------|----------|------|
| **Docker / docker-compose** | 둘 다 가능 | 여러 행은 YAML `\|` 사용; 단일 행은 `.env`에서 |
| **Railway / Docker** | 단일 행 (`\n` 이스케이프) | 입력 필드는 일반적으로 실제 줄바꿈을 지원하지 않습니다 |
| **Linux .env 파일** | 여러 행 (따옴표 사용) | 따옴표가 올바르게 닫혀 있는지 확인하세요 |

**문제 해결**: FCM 변수가 설정되어 있지만 Android 푸시가 작동하지 않는 경우 서버 로그를 확인하세요:
- `[FCM] No access token available` → 개인 키 형식 오류 (줄바꿈 문제)
- `[FCM] ✅ Push sent to user xxx` → FCM 전송 정상, 클라이언트 측 문제
- FCM 로그가 전혀 없음 → `FCM_PROJECT_ID`가 설정되지 않았거나 `fcm_tokens` 테이블에 토큰이 없음

### ntfy 푸시 (Google 서비스 없는 중국산 Android 기기)

Google Mobile Services가 없는 Android 기기 (Huawei, Xiaomi, OPPO, vivo 등)의 경우, PaperPhonePlus은 [ntfy](https://ntfy.sh)를 통한 푸시 알림을 지원합니다.

**기본 설정 (설정 불필요)**: 공개 ntfy.sh 서비스를 사용합니다. 추가 설정이 필요 없습니다.

**선택적 설정** (셀프 호스팅 ntfy 서버용):

```env
NTFY_BASE_URL=https://your-ntfy-server.com
NTFY_TOKEN=your_optional_auth_token
```

**사용자 설정 흐름**:
1. ntfy 앱을 설치합니다 ([Google Play](https://play.google.com/store/apps/details?id=io.heckel.ntfy) / [F-Droid](https://f-droid.org/packages/io.heckel.ntfy/) / [직접 다운로드](https://ntfy.sh))
2. PaperPhonePlus 설정을 열고 "ntfy 푸시" 카드를 찾습니다
3. 표시된 토픽 이름을 복사하고 ntfy 앱에서 구독합니다
4. "푸시 등록"을 탭하여 등록을 완료합니다

> **보안 참고**: ntfy 알림에는 알림 제목과 요약이 평문으로 포함됩니다 (실제 메시지 내용이 아님). 더 높은 보안을 위해 ntfy 서버를 셀프 호스팅하는 것을 고려하세요.

### APNS 푸시 (iOS 네이티브 앱)

APNS (Apple Push Notification Service)는 Capacitor로 빌드된 iOS 네이티브 앱에 푸시 알림을 전송합니다. 두 가지 설정 옵션이 있습니다:

#### 옵션 A: 직접 설정 (앱 개발자 서버)

1. [Apple Developer](https://developer.apple.com/account)에 로그인 → **Certificates, Identifiers & Profiles** → **Keys**
2. **+** 클릭하여 새 Key 생성 → **Apple Push Notifications service (APNs)** 체크 → 등록
3. **`.p8` 파일 다운로드** (⚠️ 한 번만 다운로드 가능!) 및 **Key ID** 기록
4. Apple Developer Membership 페이지에서 **Team ID** 기록 (10자 영숫자)
5. `.env`에 추가:

```env
APNS_TEAM_ID=AB12CD34EF
APNS_KEY_ID=LH4Z9YN3P7
APNS_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----\nMIGTAgEA...(.p8 파일 내용)...\n-----END PRIVATE KEY-----"
APNS_BUNDLE_ID=com.yourcompany.paperphoneplus
APNS_SANDBOX=false
```

> `APNS_SANDBOX`: 개발/TestFlight 빌드의 경우 `true`, App Store 프로덕션의 경우 `false`로 설정합니다.

#### 옵션 B: 푸시 릴레이 경유 (셀프 호스팅 서버)

다른 사람의 iOS 앱 (예: App Store에서 다운로드)을 사용하는 경우 개발자의 Apple 자격 증명이 없으므로 APNS 푸시를 직접 전송할 수 없습니다. 대신 **푸시 릴레이**를 사용하세요.

**작동 방식:**

```
┌──────────────────────┐       ┌─────────────────────────┐       ┌─────────┐
│  셀프 호스팅 서버     │  HTTP  │  앱 개발자 서버           │  APNS  │  Apple  │
│  (Apple 자격 증명 없음)│──────→│  (.p8 Key + 릴레이 보유)  │──────→│  ──→ 📱 │
│                       │       │                          │       └─────────┘
│  APNS_RELAY_URL=...   │       │  APNS_TEAM_ID=...        │
│  APNS_RELAY_KEY=...   │       │  APNS_RELAY_SECRET=...   │
└──────────────────────┘       └─────────────────────────┘
```

**1단계: 앱 개발자가 릴레이 엔드포인트를 활성화합니다**

앱 개발자의 서버 (이미 APNS 자격 증명이 있는)에서 릴레이 시크릿을 설정합니다:

```env
# 앱 개발자 서버 .env (이미 APNS_TEAM_ID 등이 설정되어 있음)
APNS_RELAY_SECRET=a_long_random_shared_secret
```

이렇게 하면 `POST /api/push-relay/apns` 푸시 릴레이 엔드포인트가 자동으로 활성화됩니다.

**2단계: 셀프 호스팅 사용자가 릴레이를 설정합니다**

셀프 호스팅 서버는 두 개의 변수만 필요합니다 — **Apple 자격 증명이 필요 없습니다**:

```env
# 셀프 호스팅 서버 .env
APNS_RELAY_URL=https://app-developer-server.com
APNS_RELAY_KEY=the_shared_secret_from_step_1
```

**작동 방식:**
1. 셀프 호스팅 서버가 오프라인 메시지를 수신 → 로컬 `apns_tokens` 테이블에서 사용자의 iOS 기기 토큰을 조회합니다
2. 기기 토큰 + 푸시 제목/본문을 HTTP POST로 릴레이에 전송합니다
3. 릴레이가 키를 검증한 후 자체 APNS 자격 증명을 사용하여 Apple에 전송합니다
4. 릴레이가 만료된 토큰 목록을 반환합니다; 셀프 호스팅 서버가 자동으로 로컬 데이터베이스를 정리합니다

> **우선순위**: 로컬 APNS 자격 증명 → 푸시 릴레이 → 건너뛰기 (무음). 둘 다 설정된 경우 로컬 직접 연결이 우선합니다.

> **보안 참고**: 릴레이는 푸시 알림 제목과 요약만 전송합니다 (예: "누군가 메시지를 보냈습니다"), 실제 메시지 내용은 전송하지 않습니다. 기기 토큰으로는 사용자 데이터를 읽을 수 없습니다.

### 푸시 릴레이 (전체 채널)



**앱 개발자**가 서버에서 릴레이 엔드포인트를 활성화합니다:

```env
# 앱 개발자 서버 .env
APNS_RELAY_SECRET=a_long_random_string
FCM_RELAY_SECRET=a_long_random_string
```

**셀프 호스팅 사용자**는 릴레이 URL과 키만 필요합니다 — **푸시 서비스 자격 증명이 필요 없습니다**:

```env
# 셀프 호스팅 서버 .env
# APNS (iOS 네이티브 푸시)
APNS_RELAY_URL=https://app-developer-server.com
APNS_RELAY_KEY=shared_secret

# FCM (Android 네이티브 푸시)
FCM_RELAY_URL=https://app-developer-server.com
FCM_RELAY_KEY=shared_secret

```

> **우선순위**: 로컬 자격 증명 → 푸시 릴레이 → 건너뛰기 (무음). 둘 다 설정된 경우 로컬 직접 연결이 우선합니다.

---

## 공식 푸시 릴레이

셀프 호스팅 서버 운영자는 공식 푸시 릴레이를 사용하여 푸시 자격 증명을 설정하지 않고도 iOS/Android 푸시 알림을 활성화할 수 있습니다:

```env
# 2026-05-18
APNS_RELAY_URL=https://619.chat
APNS_RELAY_KEY=EzmpqftbsENaRUO6BTABxLV96q7RuEDyokXJr1DWdDjL54cLg7yXVUQqydCQvxrX
FCM_RELAY_URL=https://619.chat
FCM_RELAY_KEY=EzmpqftbsENaRUO6BTABxLV96q7RuEDyokXJr1DWdDjL54cLg7yXVUQqydCQvxrX
```

위 줄을 셀프 호스팅 서버의 `.env` 파일에 추가하세요.

---

## 라이선스
이 프로젝트는 [GNU Affero General Public License v3.0 (AGPL-3.0)](LICENSE) 하에 라이선스가 부여됩니다.
