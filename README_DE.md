🌐 **Andere Sprachen:** [中文](README.md) · [English](README_EN.md) · [日本語](README_JA.md) · [한국어](README_KO.md) · [Français](README_FR.md) · [Русский](README_RU.md) · [Español](README_ES.md)

Eine WeChat-ähnliche Ende-zu-Ende-verschlüsselte Instant-Messaging-App mit zustandslosem ECDH + XSalsa20-Poly1305 Pro-Nachricht-Verschlüsselung, Echtzeit-Videoanrufen, lokalem persistentem Dateispeicher, Mehrsprachigkeit sowie nativen Clients für Android, iOS, Windows und macOS.

[![Rust](https://img.shields.io/badge/Rust-stable-orange)](#) [![React](https://img.shields.io/badge/React-19-blue)](#) [![TypeScript](https://img.shields.io/badge/TypeScript-5.7-blue)](#) [![MySQL](https://img.shields.io/badge/MySQL-8.0-blue)](#) [![Redis](https://img.shields.io/badge/Redis-7.x-red)](#) [![WebRTC](https://img.shields.io/badge/WebRTC-LiveKit%20SFU-orange)](#) [![License: AGPL v3](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](LICENSE)


[![Version](https://img.shields.io/badge/Version-2.8.4-orange)](client/package.json) [![Server](https://img.shields.io/badge/Server-2.8.5-blue)](server/Cargo.toml)

**Server 2.8.5** Unter Benutzer können Admins einzelne Identitätsschlüssel zurücksetzen. Den Client dieses Standes installieren, auf einem vertrauenswürdigen Gerät anmelden und Kontakte erneut prüfen. Alte Nachrichten können unlesbar werden. [↗](DEPLOY_EN.md)

**2.8.4** Lokale Sprach- und Videoanrufe sowie Gruppenkonferenzen erfordern Ende-zu-Ende-Verschlüsselung. Clients und Server gemeinsam aktualisieren. Ohne Verschlüsselung wird der Anruf beendet. [LiveKit](MEETING_DEPLOYMENT.md)

**2.8.3** Tippe in den Kontakten auf den Namen oder im Chat auf den Titel. Das Profil zeigt Bild, Spitznamen, vollständige Adresse und Onlinestatus. Du kannst eine Notiz speichern, Nachrichten senden, die Identität prüfen, Sicherheitsnummern vergleichen oder den Kontakt entfernen. Anrufe sind nur lokal verfügbar. Aktualisiere beide Server und Clients auf 2.8.3. Deine Notiz bleibt auf deinem Server und wird nicht an die andere Person gesendet. Momente sind nur für Freunde auf demselben Server sichtbar.

**2.8.2** Serverübergreifende Chats verwenden dieselbe Ansicht wie lokale Chats. Antworten mit Zitat, Sammeldownloads, Sticker, Bilder, Videos, Sprachnachrichten und Dateien sind verfügbar. Die untere Navigation ist ausgeblendet. Sprach- und Videoanrufe bleiben lokal. Für Lesebestätigungen, Tippanzeige und synchronisierte Löschfristen müssen beide Clients und Server auf 2.8.2 aktualisiert werden. Pro verschlüsseltem Anhang sind bis zu 64 MiB möglich.

<details>
<summary>2.6.7–2.8.0</summary>

**2.8.0** prüft lokale Chronikvideos, ergänzt fehlende Vorschaubilder und entfernt schwarze. Server und Client suchen in späteren Bildern nach einer geeigneten Vorschau. Ohne Fund erscheint der Video-Platzhalter.

**Server 2.7.9** ergänzt fehlende Video-Vorschaubilder und ersetzt schwarze Vorschaubilder. Bei einem schwarzen Anfangsbild prüft die Reparatur zufällige spätere Zeitpunkte und sucht bei Bedarf für begrenzte Zeit Bild für Bild.

**Server 2.7.8** ergänzt die Verwaltung um „Chronik verwalten“. Die Verwaltung kann fehlende Vorschaubilder für lokal gespeicherte Videos ergänzen und alle bestehenden lokalen Beiträge für föderierte Chroniken freigeben oder sperren. Die Oberfläche unterstützt acht Sprachen. Für die Freigabe muss die serverweite Veröffentlichung aktiviert sein.

**Client 2.7.8** wählt beim Erstellen eines Beitrags die Veröffentlichung in föderierten Chroniken standardmäßig aus, sofern der Server sie erlaubt. Deaktiviere das Kontrollkästchen für einen lokalen Beitrag. Bei aktivierter und gesperrter Textdarstellung markiert das Profil den Nachrichtenschutz rot. Der Hinweis kann geschlossen oder dauerhaft ausgeblendet werden.

**2.7.7** Wenn du einen Beitrag schließt, kehrst du zur gleichen Stelle in der Chronik zurück. Videos werden erst beim Öffnen des Beitrags geladen. Listen und Beiträge bleiben fünf Minuten im Cache und lassen sich jederzeit manuell aktualisieren. Gespeicherte Medien bleiben nach dem Wiederverbinden verfügbar. Die Passwortabfrage beim Start entfällt. Die Textdarstellung kannst du unter „Nachrichtenschutz“ entsperren.

**2.7.2** Die Verwaltung gibt die Quellen der Chronik frei. Der Client zeigt die freigegebenen Server automatisch an. Suche in den Kontakten nach `bob1@example.com`, sende eine Freundschaftsanfrage und tausche nach der Annahme Ende-zu-Ende-verschlüsselte Textnachrichten aus. Gruppenbesitzer können Freunde von anderen Servern einladen oder einen serverübergreifenden QR-Code erstellen. Alle verwenden dieselbe bestehende Unterhaltung mit bis zu 2000 Mitgliedern. Bilder, Videos, Sprachnachrichten und Dateien werden vor dem Hochladen verschlüsselt. Sprach- und Videoanrufe sind auf Mitglieder desselben Servers beschränkt. [Bereitstellungsanleitung auf Englisch](DEPLOY_EN.md#federated-friends-and-groups)

**2.6.8** Das gemeinsame Frontend nutzt Lucide-Symbole für die gegenseitige Identitätsprüfung, den Status von Gruppennachrichten, Anrufe, QR-Scans und Einstellungen. Im Chat stehen weiterhin Emojis, zuletzt verwendete Emojis und Sticker zur Verfügung.

**2.6.7**: Unter Profil → Kontolöschung kannst du dein Konto nach 3 Monaten, 6 Monaten, 1 Jahr, 2 Jahren oder 3 Jahren ohne Anmeldung automatisch löschen lassen. Standardmäßig gilt 1 Jahr. Jede erfolgreiche Anmeldung startet die Frist neu. Auf derselben Seite kannst du die sofortige Löschung mit deinem Passwort bestätigen.

Auf dem Anmeldebildschirm kannst du über „Passwort vergessen?“ mit deinem Benutzernamen und dem sechsstelligen Code deiner Authenticator-App ein neues Passwort setzen. Die Wiederherstellung setzt eine zuvor aktivierte Zwei-Faktor-Authentifizierung voraus. Nach dem Zurücksetzen werden bisherige Geräte abgemeldet.

</details>

[![Google Play](https://img.shields.io/badge/Google%20Play-Herunterladen-green?logo=google-play)](https://play.google.com/store/apps/details?id=com.fm619.paperphoneplus)
[![F-Droid](https://img.shields.io/badge/F--Droid-Herunterladen-1976D2?logo=f-droid)](https://f-droid.org/zh_Hans/packages/com.fm619.paperphoneplus/)
[![App Store](https://img.shields.io/badge/App%20Store-Herunterladen-blue?logo=apple)](https://apps.apple.com/us/app/paperphoneplus/id6769265178)
[![Windows](https://img.shields.io/badge/Windows-Client-blue?logo=windows)](https://github.com/619dev/ppp-win/releases)
[![Mac](https://img.shields.io/badge/Mac-Client-black?logo=apple)](https://github.com/619dev/ppp-mac/releases)

---

<details>
<summary>📸 Screenshots (zum Erweitern klicken)</summary>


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

## Funktionen
| Funktion | Beschreibung |
|----------|--------------|
| 🔐 Ende-zu-Ende-Verschlüsselung | Private Nachrichten verwenden X25519 für den Schlüsselaustausch und Ed25519 für Signaturen. Sicherheitsnummern über einen vertrauenswürdigen Kanal vergleichen. |
| 🗝️ Zero-Knowledge-Verschlüsselung | Bei verschlüsselten Unterhaltungen speichert der Server Chiffretext, verarbeitet jedoch weiterhin notwendige Konto-, Kontakt-/Gruppen-, Routing- und Push-Metadaten. Private Identitätsschlüssel und Sender Keys bleiben lokal: Web nutzt mit AES-GCM geschütztes IndexedDB, Android-, iOS-, Windows- und macOS-Clients den sicheren Speicher des Betriebssystems |
| 🎭 Textdarstellung und Zusatzverschlüsselung | Unter Profil > Nachrichtenschutz ein Zusatzpasswort für alle Chats auf diesem Gerät festlegen und Inhalte in einer von acht Textdarstellungen anzeigen; manuelle und automatische Sperre |
| 📹 Video- & Audioanrufe | LiveKit-SFU für 1:1-Anrufe und Konferenzen (bis zu 100 Teilnehmer), Alle stummschalten und Vortragsmodus |
| 🎙️ Stimmverzerrer | Echtzeit-Stimmeffekte für Sprachnachrichten, 1:1-Anrufe und Gruppenanrufe — 3 Modi (0.8x tief / 1.0x normal / 1.2x hoch), basierend auf Web Audio API |
| 📱 Sitzungspersistenz | 30-minütige Access Tokens mit automatisch verlängerten 90-Tage-Geräte-Refresh-Sitzungen; Netzwerk-, IP-, VPN- und Proxywechsel werden ohne Passworteingabe wiederhergestellt |
| 📨 Zuverlässige Nachrichtensynchronisierung | Bidirektionaler Heartbeat, Erkennung halboffener Verbindungen, persistenter Postausgang, idempotente Nachrichten-IDs und Cursor-Nachsynchronisierung über Serversequenzen |
| 📴 Offline-Zugriff | Kontogetrennter Cache für Kontakte, Gruppen, bis zu 2.000 Nachrichten je Unterhaltung, Momente, Timeline und Medien; Offline-Sendungen werden automatisch wiederholt |
| 🔎 Unicode-Freundessuche | IME-Kompositionsschutz, NFC-Normalisierung und UTF-8-Abfragekodierung ermöglichen die zuverlässige Suche chinesischer Benutzernamen und Spitznamen |
| 👥 Gruppenchat | Bis zu 2.000 Mitglieder. Sender-Key-Verschlüsselung und signierte Nachrichten. Bei Mitgliederwechsel werden die Schlüssel erneuert. |
| 👫 Freundesystem | Freundschaftsanfragen erfordern Genehmigung mit bis zu 512 Zeichen Nachricht; Spitznamen; Multi-Tag-Gruppierung |
| ⏱️ Automatisches Löschen | 5 Stufen (nie / 1 Tag / 3 Tage / 1 Woche / 1 Monat), von beiden Seiten in DMs einstellbar, nur Besitzer in Gruppen |
| 🔔 Native push notifications | FCM + ntfy + APNS for Android and iOS clients |
| 🌐 Mehrsprachig | Chinesisch, Englisch, Japanisch, Koreanisch, Französisch, Deutsch, Russisch, Spanisch — Autoerkennung + manueller Wechsel |
| 📱 Nativer iOS-Client | Verbindet sich mit dem selbst gehosteten Backend |
| 📱 Android Native App | Verfügbar bei [Google Play](https://play.google.com/store/apps/details?id=com.fm619.paperphoneplus) und [F-Droid](https://f-droid.org/zh_Hans/packages/com.fm619.paperphoneplus/), mit FCM-Push-Unterstützung |
| 📱 iOS Native App | Verfügbar im [App Store](https://apps.apple.com/us/app/paperphoneplus/id6769265178), mit APNS-Push-Unterstützung |
| 🖥️ Windows Desktop-Client | Native Windows-Desktopanwendung, [hier herunterladen](https://github.com/619dev/ppp-win/releases) |
| 🍎 Mac Desktop-Client | Native Mac-Desktopanwendung, [hier herunterladen](https://github.com/619dev/ppp-mac/releases) |
| 💬 Rich-Messaging | Text, Bilder, Video, Dokumentdateien, Sprachnachrichten, 200+ Emojis, Telegram-Stickerpakete, Lesebestätigungen, Tippanzeigen |
| 📤 Datei-Upload | Bis zu 500 MB pro Datei; permanente Profil-/Feed-Medien und ablaufende Chat-Anhänge |
| 🌐 Momente | WeChat-ähnlicher sozialer Feed: Text + bis zu 9 Fotos oder 1 Video (≤ 10 Min.), Likes, Kommentare, Tag-basierte Sichtbarkeit |
| 👤 Benutzerprofil | Kontaktprofilseite mit bidirektionalen Momente-Datenschutzkontrollen |
| 📰 Timeline | Xiaohongshu-ähnlicher öffentlicher Feed — zweispaltiges Masonry-Layout, anonyme Beiträge, Likes & Kommentare |
| 🏷️ Freund-Tags | Mehrere Tags pro Freund vergeben (12-Farben-Palette), Kontakte nach Tag filtern |
| 🗂️ Lokaler Dateispeicher | Persistentes Volume mit getrennten permanenten und temporären Verzeichnissen |
| 🔑 Zwei-Faktor-Authentifizierung (2FA) | Google Authenticator–kompatibles TOTP, 8 Wiederherstellungscodes, erzwungen bei Anmeldung |
| 📷 QR-Code scannen & teilen | QR-Codes scannen zum Hinzufügen von Freunden oder Beitreten von Gruppen mit konfigurierbarem Ablaufdatum |
| 🏗️ Self-hosting | Deploy the backend with Docker Compose; connect using an official native client |
| 🌐 Proxy-Einstellungen | SOCKS5 / HTTP / HTTPS Proxy-Unterstützung — konfigurierbar auf Login- und Einstellungsseiten mit Serveradresse, Port, Benutzername und Passwort für eingeschränkte Netzwerkumgebungen |
| 🛡️ Inhaltsmoderation | Benutzermeldungen (6 Kategorien) + Benutzer blockieren (sofortige Ausblendung von Beiträgen/Nachrichten) + Nutzungsbedingungen (EULA) |
| 🔧 Admin-Panel | Eingebettetes Web-Admin-Dashboard (`/admin`, Pfad konfigurierbar), passwortgeschützt, Meldungen prüfen, Inhalte löschen, Benutzer sperren — 8 Sprachen |

---

## Änderungsprotokoll

Der vollständige Versionsverlauf wurde nach [changelog.md](changelog.md) verschoben.

---

## Sitzungswiederherstellung und Nachrichtenzuverlässigkeit

PaperPhonePlus behandelt lokalen Kontostatus, Echtzeitverbindung und Nachrichtensynchronisierung getrennt. Ein offener WebSocket gilt erst nach `auth_ok` als einsatzbereit. Bidirektionale `ping/pong`-Heartbeats erkennen halboffene Verbindungen nach VPN-/IP-Wechseln, WLAN-/Mobilfunkübergängen oder App-Unterbrechungen.

- Access Tokens gelten 30 Minuten. Geräte-Refresh-Tokens gelten 90 Tage und werden bei aktiver Nutzung verlängert, sodass die Erneuerung ohne Passworteingabe erfolgt.
- Bereits mit einer älteren Version angemeldete Geräte werden automatisch aktualisiert, solange ihr vorhandenes Token gültig ist. Ist es bereits abgelaufen, ist eine einmalige erneute Anmeldung erforderlich.
- Jede ausgehende Nachricht besitzt eine stabile `client_msg_id`. Nachrichten ohne Server-ACK bleiben im persistenten lokalen Postausgang und werden mit derselben ID erneut gesendet; eine Eindeutigkeitsbedingung verhindert doppelte Einträge.
- Jede gespeicherte Nachricht besitzt eine monoton steigende `server_seq`. Nach Anmeldung, Wiederverbindung und Rückkehr in den Vordergrund synchronisiert der Client per Cursor fehlende Nachrichten nach.
- Explizite Abmeldung und Gerätewiderruf machen die dauerhafte Serversitzung ungültig. Gewöhnliche Transportfehler und IP-Wechsel erhalten sie.

> [!IMPORTANT]
> Bei einem Upgrade zuerst den Server und danach die Clients bereitstellen. Der Server führt die Zuverlässigkeitsmigration automatisch aus und verweigert den Start, wenn kritische Spalten fehlen. Vor Produktions-Upgrades MySQL sichern.

---

## Technologie-Stack
```
Backend (server/)
  Rust (Axum 0.8) — Hochleistungs-Async-Web-Framework
  sqlx + MySQL 8.0 — Benutzer-/Nachrichtenpersistenz
  deadpool-redis + Redis 7 — Online-Präsenz + knotenübergreifendes Routing
  aws-sdk-s3 — nur zur schreibgeschützten Migration alter Cloudflare-R2-Daten
  argon2 + jsonwebtoken Authentifizierung

Shared frontend source (client/, not deployed independently)
  React 19 + TypeScript + Vite 6
  Zustand Zustandsverwaltung
  libsodium-wrappers-sumo (WebAssembly — Curve25519 / XSalsa20-Poly1305)
  WebRTC API — Video-/Sprachanrufe
  Web Audio API — Echtzeit-Stimmverzerrer (ScriptProcessorNode Audio-Kette)

Kryptographische Schicht
  Zustandsloses ECDH + XSalsa20-Poly1305 — Einmal-Schlüsselpaar pro Nachricht
  Lokaler Schlüsselschutz: AES-GCM-geschütztes IndexedDB im Web; sicherer Betriebssystemspeicher unter Android/iOS/Windows/macOS
  Private Identitätsschlüssel und Sender Keys bleiben lokal und werden nie an den Server gesendet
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

## Stimmverzerrer

Sprachnachrichten, 1:1-Anrufe und Gruppenanrufe unterstützen Echtzeit-Stimmverzerrung mit 3 wählbaren Modi:

| Modus | Geschwindigkeit | Effekt |
|-------|----------------|--------|
| 🐢 Langsam | 0.8x | Tiefere, dunklere Stimme — ideal für Anonymität |
| 🔊 Normal | 1.0x | Originalstimme, keine Verarbeitung |
| 🐇 Schnell | 1.2x | Höhere Stimme — lustig und verspielt |

**Funktionsweise**: Verwendet die Web Audio API zum Aufbau einer Audio-Verarbeitungskette (AudioContext → MediaStreamSource → ScriptProcessorNode → MediaStreamDestination), die Tonhöhe/Geschwindigkeit des Mikrofoneingangs in Echtzeit anpasst.

- **Sprachnachrichten**: Stimmmodus während der Aufnahme wählen. Die exportierte `.webm`-Datei enthält bereits den Stimmeffekt — Empfänger können die Originalstimme nicht wiederherstellen, was echtes anonymes Messaging ermöglicht
- **1:1 / Gruppenanrufe**: Tippen Sie während eines Anrufs auf die Stimmverzerrer-Taste, um durch die Modi zu wechseln. Die verarbeitete Audiospur ersetzt das Original über `LiveKit LocalAudioTrack.replaceTrack()`

> Keine serverseitige Konfiguration erforderlich. Der Stimmverzerrer läuft vollständig clientseitig.

---

## Textdarstellung und Zusatzverschlüsselung

Unter **Profil > Nachrichtenschutz** kann ein Zusatzpasswort für alle Chats auf diesem Gerät aktiviert werden. Vor dem Senden wird der Inhalt verschlüsselt und in die gewählte Textdarstellung umgewandelt; danach schützt ihn erneut die bestehende E2EE für private Chats (X25519 / ML-KEM-768) oder die Sender-Key-Verschlüsselung für Gruppen. Dies ist eine zweite Schutzschicht oberhalb der bestehenden E2EE. Zur Wahl stehen **buddhistischer Text, zufälliges Chinesisch, I-Ging-Symbole, Hangul, ägyptische Hieroglyphen, Keilschrift, Grundwerte-Text und Buchstaben und Zahlen**.

- Das Passwort wird weder hochgeladen noch synchronisiert. Beide Teilnehmer eines privaten Chats bzw. alle Gruppenmitglieder müssen dasselbe Zusatzpasswort auf ihren Geräten einrichten.
- Die Textdarstellungen müssen nicht übereinstimmen. Jede Nachricht enthält ihre Darstellungskennung, sodass die Empfängerseite die vom Absender gewählte Darstellung automatisch erkennt und dekodiert. Beispielsweise kann eine Person buddhistischen Text und die andere Hangul verwenden; bei identischem Zusatzpasswort können beide die Nachrichten normal entschlüsseln. Die eigene Einstellung bestimmt nur die Darstellung der selbst gesendeten Geheimtexte.
- Bei unterschiedlichen Passwörtern funktionieren E2EE und Zustellung weiterhin, aber nur der formatierte Geheimtext ist sichtbar; der Originaltext bleibt unlesbar.
- Das Passwort muss mindestens acht Zeichen lang sein und verbleibt nur im entsperrten Zustand im Arbeitsspeicher. Lokal werden nur Salt und Prüfinformation gespeichert.
- Sofort sperren oder **5 / 15 / 30 / 60 Minuten** nach Verlassen des Vordergrunds automatisch sperren. Gesperrt wird nur der formatierte Geheimtext angezeigt.
- Zum Deaktivieren muss das korrekte Passwort immer erneut eingegeben werden, auch im entsperrten Zustand.
- Die Textdarstellung ist eine zusätzliche Absicherung oberhalb der E2EE und **ersetzt, umgeht oder schwächt sie nicht**.

---

## Umgebungsvariablen
| Variable | Beschreibung | Standard |
|----------|-------------|----------|
| `PORT` | Server-Port | `3000` |
| `JWT_SECRET` | JWT-Signierungsschlüssel (**in Produktion ändern**) | dev_secret |
| `DB_HOST` / `DB_PASS` / `DB_NAME` | MySQL-Verbindung | — |
| `REDIS_HOST` / `REDIS_PASS` | Redis-Verbindung | — |
| `UPLOAD_DIR` | Lokales persistentes Dateiverzeichnis | `./uploads` |
| `CHAT_FILE_RETENTION_DAYS` | Aufbewahrung von Chat-Anhängen; `0` deaktiviert die Bereinigung | `14` |
| `R2_*` | Nur für die Migration alter R2-Daten; in Bereitstellungsvorlagen nicht mehr vorbelegt, während der Migration manuell setzen und danach entfernen | — |
| `LIVEKIT_URL` | Öffentliche LiveKit-WebSocket-Adresse für alle Anrufe | — |
| `LIVEKIT_API_KEY` | Gemeinsamer API-Schlüssel für Server und LiveKit | — |
| `LIVEKIT_API_SECRET` | Gemeinsames API-Secret für Server und LiveKit | — |
| `FCM_PROJECT_ID` | Firebase Projekt-ID (optional, Capacitor Android) | — |
| `FCM_CLIENT_EMAIL` | Firebase-Dienstkonto-E-Mail (optional) | — |
| `FCM_PRIVATE_KEY` | Firebase-Dienstkonto Private Key (optional, unterstützt sowohl `\n`-Escape als auch echte Zeilenumbrüche; siehe unten) | — |
| `FCM_RELAY_SECRET` | FCM Push-Relay-Geheimnis (optional, auf Relay-Host setzen) | — |
| `FCM_RELAY_URL` | FCM Push-Relay-URL (optional, selbstgehostete Server zeigen auf Relay-Host) | — |
| `FCM_RELAY_KEY` | FCM Push-Relay-Auth-Schlüssel (optional, muss mit `FCM_RELAY_SECRET` des Relay-Hosts übereinstimmen) | — |
| `NTFY_BASE_URL` | ntfy Server-URL (optional, nutzt standardmäßig öffentlichen ntfy.sh-Dienst) | `https://ntfy.sh` |
| `NTFY_TOKEN` | ntfy Auth-Token (optional, für selbstgehostete Server) | — |
| `APNS_TEAM_ID` | Apple Developer Team ID (optional, iOS native Push) | — |
| `APNS_KEY_ID` | APNS Auth Key ID (optional) | — |
| `APNS_PRIVATE_KEY` | APNS .p8 Private Key Inhalt (optional, unterstützt `\n`-Escape) | — |
| `APNS_BUNDLE_ID` | iOS App Bundle Identifier (optional) | — |
| `APNS_SANDBOX` | APNS Sandbox-Modus (optional, `true` für Entwicklung/TestFlight) | `false` |
| `APNS_RELAY_SECRET` | Push-Relay-Geheimnis (optional, auf Relay-Host setzen) | — |
| `APNS_RELAY_URL` | Push-Relay-URL (optional, selbstgehostete Server zeigen auf Relay-Host) | — |
| `APNS_RELAY_KEY` | Push-Relay-Auth-Schlüssel (optional, muss mit `APNS_RELAY_SECRET` des Relay-Hosts übereinstimmen) | — |
| `TELEGRAM_BOT_TOKEN` | Telegram Bot Token (optional) | — |
| `STICKER_PACKS` | Benutzerdefinierte Stickerpakete (optional, `Name:Label`) | 12 integrierte Standards |
| `ADMIN_PATH` | Admin-Panel URL-Pfad | `/admin` |
| `ADMIN_PASSWORD` | Admin-Panel Passwort (**in Produktion ändern**) | `admin123` |

### FCM Private Key Zeilenumbruch-Behandlung

Das `private_key`-Feld in der Firebase-Dienstkonto-JSON-Datei enthält einen RSA-Privatschlüssel im PEM-Format, der **echte Zeilenumbrüche** (`\n`, ASCII 0x0A) zwischen jeder 64-Zeichen-Zeile erfordert. Viele Bereitstellungsplattformen (Railway, Docker) speichern Umgebungsvariablen jedoch als einzeilige Strings und konvertieren `\n` in die wörtliche Zwei-Zeichen-Sequenz `\` + `n`.

**Dies ist die häufigste Ursache für FCM-Push-Benachrichtigungsfehler** — der PEM-Parser schlägt stillschweigend fehl und es werden keine Push-Benachrichtigungen gesendet, ohne Fehlerprotokolle.

**Der Server behandelt dies automatisch**: `fcm.rs` normalisiert wörtliche `\n`-Sequenzen zurück zu echten Zeilenumbrüchen vor dem Parsing. Beide Formate funktionieren:

- **Einzeilig (empfohlen für Cloud-Plattformen)**: Den rohen `private_key`-Wert aus der JSON-Datei mit `\n`-Escapes einfügen:
  ```
  FCM_PRIVATE_KEY=-----BEGIN PRIVATE KEY-----\nMIIEvQ...\n-----END PRIVATE KEY-----\n
  ```

- **Mehrzeilig (für .env-Dateien)**: Den vollständigen PEM-Inhalt in Anführungszeichen mit echten Zeilenumbrüchen einschließen:
  ```
  FCM_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----
  MIIEvQ...
  -----END PRIVATE KEY-----"
  ```

| Plattform | Empfohlenes Format | Hinweise |
|-----------|-------------------|----------|
| **Docker / docker-compose** | Beides | YAML `\|` für mehrzeilig; einzeilig in `.env` |
| **Railway / Docker** | Einzeilig (`\n` escaped) | Eingabefelder unterstützen typischerweise keine echten Zeilenumbrüche |
| **Linux .env-Datei** | Mehrzeilig (in Anführungszeichen) | Sicherstellen, dass Anführungszeichen korrekt geschlossen sind |

**Fehlerbehebung**: Wenn FCM-Variablen gesetzt sind, aber Android-Push nicht funktioniert, Serverprotokolle prüfen:
- `[FCM] No access token available` → Private Key Format-Fehler (Zeilenumbruch-Problem)
- `[FCM] ✅ Push sent to user xxx` → FCM-Versand funktioniert, Problem ist clientseitig
- Keine FCM-Protokolle → `FCM_PROJECT_ID` nicht gesetzt oder kein Token in der `fcm_tokens`-Tabelle

### ntfy Push (Chinesische Android-Geräte ohne Google-Dienste)

Für Android-Geräte ohne Google Mobile Services (Huawei, Xiaomi, OPPO, vivo usw.) unterstützt PaperPhonePlus Push-Benachrichtigungen über [ntfy](https://ntfy.sh).

**Standard-Setup (Null-Konfiguration)**: Nutzt den öffentlichen ntfy.sh-Dienst. Keine zusätzliche Konfiguration erforderlich.

**Optionale Konfiguration** (für selbstgehostete ntfy-Server):

```env
NTFY_BASE_URL=https://your-ntfy-server.com
NTFY_TOKEN=your_optional_auth_token
```

**Benutzer-Setup**:
1. ntfy App installieren ([Google Play](https://play.google.com/store/apps/details?id=io.heckel.ntfy) / [F-Droid](https://f-droid.org/packages/io.heckel.ntfy/) / [Direktdownload](https://ntfy.sh))
2. PaperPhonePlus-Einstellungen öffnen und die „ntfy Push"-Karte finden
3. Den angezeigten Topic-Namen kopieren und in der ntfy App abonnieren
4. Auf „Push registrieren" tippen, um die Registrierung abzuschließen

> **Sicherheitshinweis**: ntfy-Benachrichtigungen enthalten Benachrichtigungstitel und Zusammenfassungen im Klartext (nicht den eigentlichen Nachrichteninhalt). Für höhere Sicherheit einen selbstgehosteten ntfy-Server verwenden.

### APNS Push (Native iOS App)

APNS (Apple Push Notification Service) sendet Push-Benachrichtigungen an native iOS-Apps, die mit Capacitor erstellt wurden. Es gibt zwei Konfigurationsmöglichkeiten:

#### Option A: Direkte Konfiguration (Server des App-Entwicklers)

1. Bei [Apple Developer](https://developer.apple.com/account) anmelden → **Certificates, Identifiers & Profiles** → **Keys**
2. **+** klicken, um einen neuen Key zu erstellen → **Apple Push Notifications service (APNs)** aktivieren → Register
3. **`.p8`-Datei herunterladen** (⚠️ kann nur einmal heruntergeladen werden!) und die **Key ID** notieren
4. **Team ID** von der Apple Developer Mitgliedschaftsseite notieren (10-stellig alphanumerisch)
5. In `.env` einfügen:

```env
APNS_TEAM_ID=AB12CD34EF
APNS_KEY_ID=LH4Z9YN3P7
APNS_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----\nMIGTAgEA...(.p8-Dateiinhalt)...\n-----END PRIVATE KEY-----"
APNS_BUNDLE_ID=com.yourcompany.paperphoneplus
APNS_SANDBOX=false
```

> `APNS_SANDBOX`: Auf `true` für Entwicklung/TestFlight-Builds, `false` für App Store-Produktion setzen.

#### Option B: Über Push Relay (Selbstgehostete Server)

Wenn Sie die iOS-App eines anderen verwenden (z.B. aus dem App Store heruntergeladen), haben Sie keine Apple-Zugangsdaten des Entwicklers und können keine APNS-Pushes direkt senden. Verwenden Sie stattdessen den **Push Relay**.

**Funktionsweise:**

```
┌──────────────────────┐       ┌─────────────────────────┐       ┌─────────┐
│  Selbstgehosteter     │  HTTP  │  Server des Entwicklers  │  APNS  │  Apple  │
│  Server               │──────→│  (hat .p8 Key + Relay)   │──────→│  ──→ 📱 │
│  (keine Apple-Creds)  │       │                          │       └─────────┘
│  APNS_RELAY_URL=...   │       │  APNS_TEAM_ID=...        │
│  APNS_RELAY_KEY=...   │       │  APNS_RELAY_SECRET=...   │
└──────────────────────┘       └─────────────────────────┘
```

**Schritt 1: App-Entwickler aktiviert den Relay-Endpunkt**

Auf dem Server des App-Entwicklers (der bereits APNS-Zugangsdaten hat) ein Relay-Geheimnis setzen:

```env
# Server des App-Entwicklers .env (hat bereits APNS_TEAM_ID usw.)
APNS_RELAY_SECRET=ein_langer_zufälliger_gemeinsamer_Schlüssel
```

Dies aktiviert automatisch den Push-Relay-Endpunkt unter `POST /api/push-relay/apns`.

**Schritt 2: Selbstgehosteter Benutzer konfiguriert den Relay**

Selbstgehostete Server benötigen nur zwei Variablen — **keine Apple-Zugangsdaten erforderlich**:

```env
# Selbstgehosteter Server .env
APNS_RELAY_URL=https://app-developer-server.com
APNS_RELAY_KEY=gemeinsamer_Schlüssel_aus_Schritt_1
```

**Ablauf:**
1. Selbstgehosteter Server empfängt eine Offline-Nachricht → fragt lokale `apns_tokens`-Tabelle nach iOS-Geräte-Tokens des Benutzers ab
2. Sendet Geräte-Tokens + Push-Titel/Inhalt per HTTP POST an den Relay
3. Relay validiert den Schlüssel und sendet dann mit eigenen APNS-Zugangsdaten an Apple
4. Relay gibt eine Liste abgelaufener Tokens zurück; der selbstgehostete Server bereinigt automatisch seine lokale Datenbank

> **Priorität**: Lokale APNS-Zugangsdaten → Push Relay → Überspringen (still). Wenn beide konfiguriert sind, hat die lokale Direktverbindung Vorrang.

> **Sicherheitshinweis**: Der Relay überträgt nur Push-Benachrichtigungstitel und Zusammenfassungen (z.B. „Jemand hat Ihnen eine Nachricht gesendet"), nicht den eigentlichen Nachrichteninhalt. Geräte-Tokens können nicht zum Lesen von Benutzerdaten verwendet werden.

### Native Push Relay



**App-Entwickler** aktiviert Relay-Endpunkte auf seinem Server:

```env
# Server des App-Entwicklers .env
APNS_RELAY_SECRET=ein_langer_zufälliger_String
FCM_RELAY_SECRET=ein_langer_zufälliger_String
```

**Selbstgehostete Benutzer** benötigen nur Relay-URL und Schlüssel — **keine Push-Service-Zugangsdaten erforderlich**:

```env
# Selbstgehosteter Server .env
# APNS (iOS native Push)
APNS_RELAY_URL=https://app-developer-server.com
APNS_RELAY_KEY=gemeinsamer_Schlüssel

# FCM (Android native Push)
FCM_RELAY_URL=https://app-developer-server.com
FCM_RELAY_KEY=gemeinsamer_Schlüssel

```

> **Priorität**: Lokale Zugangsdaten → Push Relay → Überspringen (still). Wenn beide konfiguriert sind, hat die lokale Direktverbindung Vorrang.

---

## Offizieller Push Relay

Selbstgehostete Server-Betreiber können den offiziellen Push Relay verwenden, um iOS/Android Push-Benachrichtigungen ohne Konfiguration von Push-Zugangsdaten zu aktivieren:

```env
# 2026-05-18
APNS_RELAY_URL=https://619.chat
APNS_RELAY_KEY=EzmpqftbsENaRUO6BTABxLV96q7RuEDyokXJr1DWdDjL54cLg7yXVUQqydCQvxrX
FCM_RELAY_URL=https://619.chat
FCM_RELAY_KEY=EzmpqftbsENaRUO6BTABxLV96q7RuEDyokXJr1DWdDjL54cLg7yXVUQqydCQvxrX
```

Diese Zeilen zur `.env`-Datei Ihres selbstgehosteten Servers hinzufügen.

---

## Lizenz
Dieses Projekt ist unter der [GNU Affero General Public License v3.0 (AGPL-3.0)](LICENSE) lizenziert.
