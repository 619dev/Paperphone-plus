🌐 **Autres langues :** [中文](README.md) · [English](README_EN.md) · [日本語](README_JA.md) · [한국어](README_KO.md) · [Deutsch](README_DE.md) · [Русский](README_RU.md) · [Español](README_ES.md)

Une application de messagerie instantanée chiffrée de bout en bout, style WeChat, avec chiffrement ECDH + XSalsa20-Poly1305 sans état par message, appels vidéo en temps réel, stockage local persistant, support multilingue et clients natifs Android, iOS, Windows et macOS.

[![Rust](https://img.shields.io/badge/Rust-stable-orange)](#) [![React](https://img.shields.io/badge/React-19-blue)](#) [![TypeScript](https://img.shields.io/badge/TypeScript-5.7-blue)](#) [![MySQL](https://img.shields.io/badge/MySQL-8.0-blue)](#) [![Redis](https://img.shields.io/badge/Redis-7.x-red)](#) [![WebRTC](https://img.shields.io/badge/WebRTC-LiveKit%20SFU-orange)](#) [![License: AGPL v3](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](LICENSE)


[![Version](https://img.shields.io/badge/Version-2.8.4-orange)](client/package.json) [![Server](https://img.shields.io/badge/Server-2.8.5-blue)](server/Cargo.toml)

**Serveur 2.8.5** Dans Utilisateurs, les administrateurs peuvent réinitialiser les clés d’un compte. Installez le client de cette révision, connectez-vous sur un appareil de confiance et vérifiez à nouveau les contacts. Les anciens messages peuvent devenir illisibles. [↗](DEPLOY_EN.md)

**2.8.4** Les appels audio et vidéo et les réunions de groupe sur le serveur local exigent le chiffrement de bout en bout. Mettez à jour les clients et le serveur ensemble. Sans chiffrement, l’appel s’arrête. [LiveKit](MEETING_DEPLOYMENT.md)

**2.8.3** Touchez le nom dans les contacts ou le titre de la conversation pour voir la photo, le pseudonyme, l’adresse complète et la présence. Vous pouvez enregistrer une note, envoyer un message, vérifier l’identité, comparer les numéros de sécurité ou retirer cet ami. Les appels restent locaux. Mettez à jour les deux serveurs et clients vers la version 2.8.3. Votre note reste sur votre serveur et n’est jamais transmise à votre contact. Les Moments sont réservés aux amis du même serveur.

**2.8.2** Les conversations entre serveurs utilisent le même écran que les conversations locales. Vous pouvez citer un message, télécharger plusieurs pièces jointes et envoyer des autocollants, des photos, des vidéos, des messages vocaux et des fichiers. La barre du bas disparaît pendant la conversation. Les appels audio et vidéo restent locaux. Mettez à jour les deux clients et les deux serveurs vers la version 2.8.2 pour les accusés de lecture, les indicateurs de saisie et la synchronisation du délai de suppression. Chaque pièce jointe chiffrée est limitée à 64 Mio.

<details>
<summary>2.6.7–2.8.0</summary>

**2.8.0** vérifie les vidéos locales du fil, complète les couvertures manquantes et retire les couvertures noires. Le serveur et le client essaient des images ultérieures. À défaut, la publication affiche le visuel de remplacement.

**Serveur 2.7.9** complète les couvertures vidéo manquantes et remplace les couvertures noires. Si la première image est noire, la réparation essaie des positions ultérieures au hasard, puis parcourt la vidéo dans la limite du temps imparti si nécessaire.

**Serveur 2.7.8** ajoute la maintenance du fil à l’interface d’administration. Elle permet de générer les couvertures manquantes des vidéos stockées localement et d’autoriser ou d’interdire la diffusion de toutes les publications locales existantes dans les fils fédérés. L’interface prend en charge huit langues. La diffusion nécessite l’activation de la publication fédérée sur le serveur.

**Client 2.7.8** coche par défaut la publication dans les fils fédérés lorsque le serveur l’autorise. Décochez la case pour publier uniquement sur ce serveur. Si l’apparence du texte est activée et verrouillée, le profil encadre en rouge la confidentialité des messages. Vous pouvez fermer le rappel ou choisir de ne plus l’afficher.

**2.7.7** En quittant une publication, vous retrouvez votre position dans le fil. Les vidéos se téléchargent à l’ouverture de la publication. Les listes et les détails sont réutilisés pendant cinq minutes et vous pouvez les actualiser à tout moment. Les médias en cache restent disponibles après reconnexion. Le mot de passe n’est plus demandé au démarrage. Déverrouillez l’apparence du texte dans « Confidentialité des messages ».

**2.7.2** L’administration active les sources du fil et le client les affiche automatiquement. Recherchez `bob1@example.com` dans les contacts et envoyez une demande d’amitié. Une fois la demande acceptée, vous pouvez échanger des messages privés chiffrés de bout en bout. Les propriétaires de groupes peuvent inviter des amis d’autres serveurs ou générer un code QR fédéré. Tous rejoignent la conversation existante, avec une liste commune de 2 000 membres au maximum. Les images, vidéos, messages vocaux et fichiers sont chiffrés avant l’envoi. Les appels audio et vidéo sont réservés aux membres locaux. [Guide de déploiement en anglais](DEPLOY_EN.md#federated-friends-and-groups)

**2.6.8** L’interface commune utilise les icônes Lucide pour la vérification mutuelle de l’identité, le statut des messages de groupe, les appels, la lecture des codes QR et les paramètres. La saisie des messages conserve les émojis, les émojis récents et les stickers.

**2.6.7** : Dans Profil → Suppression du compte, choisissez une suppression automatique après 3 mois, 6 mois, 1 an, 2 ans ou 3 ans sans connexion. Le délai par défaut est d’un an et repart à chaque connexion réussie. Vous pouvez aussi confirmer la suppression immédiate avec votre mot de passe sur la même page.

Sur l’écran de connexion, « Mot de passe oublié ? » permet de choisir un nouveau mot de passe avec votre nom d’utilisateur et le code à six chiffres de votre application d’authentification. La récupération exige que la double authentification ait été activée au préalable. La réinitialisation déconnecte les appareils déjà connectés.

</details>

[![Google Play](https://img.shields.io/badge/Google%20Play-Télécharger-green?logo=google-play)](https://play.google.com/store/apps/details?id=com.fm619.paperphoneplus)
[![F-Droid](https://img.shields.io/badge/F--Droid-Télécharger-1976D2?logo=f-droid)](https://f-droid.org/zh_Hans/packages/com.fm619.paperphoneplus/)
[![App Store](https://img.shields.io/badge/App%20Store-Télécharger-blue?logo=apple)](https://apps.apple.com/us/app/paperphoneplus/id6769265178)
[![Windows](https://img.shields.io/badge/Windows-Client-blue?logo=windows)](https://github.com/619dev/ppp-win/releases)
[![Mac](https://img.shields.io/badge/Mac-Client-black?logo=apple)](https://github.com/619dev/ppp-mac/releases)

---

<details>
<summary>📸 Captures d'écran (cliquez pour agrandir)</summary>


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

## Fonctionnalités
| Fonctionnalité | Description |
|----------------|-------------|
| 🔐 Chiffrement de bout en bout | Les messages privés utilisent X25519 pour l’échange de clés et Ed25519 pour les signatures. Comparez les numéros de sécurité via un canal fiable. |
| 🗝️ Chiffrement à connaissance nulle | Pour les conversations chiffrées, le serveur stocke le texte chiffré tout en traitant les métadonnées indispensables de compte, de contacts/groupes, de routage et de notifications. Les clés privées d'identité et les Sender Keys restent locales : le Web utilise IndexedDB enveloppé par AES-GCM, tandis que les clients Android, iOS, Windows et macOS utilisent le stockage sécurisé du système |
| 🎭 Apparence du texte et chiffrement supplémentaire | Dans Profil > Confidentialité des messages, définissez un mot de passe supplémentaire pour toutes les conversations de cet appareil et affichez le contenu avec l'une des huit apparences ; verrouillage manuel et automatique pris en charge |
| 📹 Appels vidéo et audio | SFU LiveKit pour les appels 1:1 et les réunions (jusqu’à 100 participants), mise en sourdine globale et mode cours |
| 🎙️ Modificateur de voix | Effets vocaux en temps réel pour les messages vocaux, appels 1:1 et appels de groupe — 3 modes (0.8x grave / 1.0x normal / 1.2x aigu), basé sur Web Audio API |
| 📱 Persistance de session | Jetons d’accès de 30 minutes avec sessions de rafraîchissement d’appareil de 90 jours ; récupération automatique après changement de réseau, IP, VPN ou proxy sans mot de passe |
| 📨 Synchronisation fiable | Heartbeat bidirectionnel, détection des connexions semi-ouvertes, boîte d’envoi persistante, identifiants idempotents et rattrapage par curseur de séquence serveur |
| 📴 Accès hors ligne | Cache isolé par compte pour contacts, groupes, jusqu’à 2 000 messages par conversation, Moments, Timeline et médias ; les envois hors ligne sont retentés automatiquement |
| 🔎 Recherche Unicode d’amis | Protection de composition IME, normalisation NFC et encodage UTF-8 pour une recherche fiable des noms d’utilisateur et pseudonymes chinois |
| 👥 Chat de groupe | Jusqu’à 2 000 membres. Les messages sont signés et chiffrés avec Sender Key. Les clés changent lorsque la composition du groupe évolue. |
| 👫 Système d'amis | Les demandes d'amitié nécessitent une approbation avec jusqu'à 512 caractères de message ; surnoms personnalisés ; regroupement par étiquettes |
| ⏱️ Suppression automatique des messages | 5 niveaux (jamais / 1 jour / 3 jours / 1 semaine / 1 mois), configurable par les deux parties en DM, uniquement par le propriétaire dans les groupes |
| 🔔 Native push notifications | FCM + ntfy + APNS for Android and iOS clients |
| 🌐 Multilingue | Chinois, anglais, japonais, coréen, français, allemand, russe, espagnol — détection automatique + changement manuel |
| 📱 iOS — Sans certificat d'entreprise | PWA via Safari « Ajouter à l'écran d'accueil », fonctionne en permanence sans signature Apple |
| 📱 App native Android | Disponible sur [Google Play](https://play.google.com/store/apps/details?id=com.fm619.paperphoneplus) et [F-Droid](https://f-droid.org/zh_Hans/packages/com.fm619.paperphoneplus/), avec support des notifications push FCM |
| 📱 App native iOS | Disponible sur l'[App Store](https://apps.apple.com/us/app/paperphoneplus/id6769265178), avec support des notifications push APNS |
| 🖥️ Client bureau Windows | Application de bureau Windows native, [télécharger ici](https://github.com/619dev/ppp-win/releases) |
| 🍎 Client bureau Mac | Application de bureau Mac native, [télécharger ici](https://github.com/619dev/ppp-mac/releases) |
| 💬 Messagerie enrichie | Texte, images, vidéo, fichiers documents, messages vocaux, 200+ emojis, packs de stickers Telegram, accusés de réception, indicateurs de saisie |
| 📤 Téléversement de fichiers | Jusqu'à 500 Mo ; médias sociaux permanents et pièces jointes de chat temporaires |
| 🌐 Moments | Fil social style WeChat : texte + jusqu'à 9 photos ou 1 vidéo (≤ 10 min), likes, commentaires, visibilité par étiquettes |
| 👤 Profil utilisateur | Page de profil de contact avec contrôles de confidentialité bidirectionnels des Moments |
| 📰 Fil d'actualité | Fil public style Xiaohongshu — mise en page masonry à deux colonnes, publications anonymes, likes et commentaires |
| 🏷️ Étiquettes d'amis | Attribuer plusieurs étiquettes par ami (palette de 12 couleurs), filtrer les contacts par étiquette |
| 🗂️ Stockage local | Volume persistant avec répertoires permanents et temporaires séparés |
| 🔑 Authentification à deux facteurs (2FA) | TOTP compatible Google Authenticator, 8 codes de récupération, obligatoire à la connexion |
| 📷 Scanner et partager des QR codes | Scanner des QR codes pour ajouter des amis ou rejoindre des groupes avec expiration configurable |
| 🏗️ Self-hosting | Deploy the backend with Docker Compose; connect using an official native client |
| 🌐 Paramètres de proxy | Support proxy SOCKS5 / HTTP / HTTPS — configurable sur les pages de connexion et de paramètres avec adresse serveur, port, identifiant et mot de passe pour les environnements réseau restreints |
| 🛡️ Modération de contenu | Signalements utilisateurs (6 catégories) + blocage d'utilisateurs (masquage instantané des publications/messages) + Conditions d'utilisation (EULA) |
| 🔧 Panneau d'administration | Dashboard web d'administration intégré (`/admin`, chemin configurable), protégé par mot de passe, examiner les signalements, supprimer le contenu problématique, bannir des utilisateurs — 8 langues |

---

## Journal des modifications

L’historique complet des versions a été déplacé vers [changelog.md](changelog.md).

---

## Récupération de session et fiabilité des messages

PaperPhonePlus sépare l’état local du compte, la connexion temps réel et la synchronisation des messages. Un WebSocket ouvert n’est utilisable qu’après réception de `auth_ok`. Les heartbeats bidirectionnels `ping/pong` détectent les connexions semi-ouvertes causées par un changement de VPN/IP, un basculement Wi-Fi/mobile ou la suspension de l’application.

- Les jetons d’accès durent 30 minutes. Les jetons de rafraîchissement d’appareil durent 90 jours et sont prolongés pendant l’utilisation active, sans redemander le mot de passe.
- Les appareils déjà connectés avec une ancienne version sont mis à niveau automatiquement tant que leur jeton reste valide. S’il a expiré, une dernière connexion manuelle est nécessaire.
- Chaque message sortant possède une `client_msg_id` stable. Sans ACK serveur, il reste dans la boîte d’envoi locale persistante et est renvoyé avec le même ID ; une contrainte d’unicité empêche les doublons.
- Chaque message stocké possède une `server_seq` croissante. Le client rattrape les messages manquants par curseur après authentification, reconnexion et retour au premier plan.
- La déconnexion explicite et la révocation d’un appareil invalident la session durable. Les erreurs réseau ordinaires et changements d’IP la conservent.

> [!IMPORTANT]
> Lors d’une mise à niveau, déployez d’abord le serveur, puis les clients. Le serveur applique et vérifie automatiquement la migration de fiabilité et refuse de démarrer si des colonnes critiques manquent. Sauvegardez MySQL avant toute mise à niveau de production.

---

## Stack technique
```
Backend (server/)
  Rust (Axum 0.8) — Framework web asynchrone haute performance
  sqlx + MySQL 8.0 — Persistance des utilisateurs/messages
  deadpool-redis + Redis 7 — Présence en ligne + routage inter-nœuds
  aws-sdk-s3 — uniquement pour la migration en lecture seule des anciennes données R2
  Authentification argon2 + jsonwebtoken

Shared frontend source (client/, not deployed independently)
  React 19 + TypeScript + Vite 6
  Gestion d'état Zustand
  libsodium-wrappers-sumo (WebAssembly — Curve25519 / XSalsa20-Poly1305)
  WebRTC API — appels vidéo / audio
  Web Audio API — modificateur de voix en temps réel (chaîne audio ScriptProcessorNode)

Couche cryptographique
  ECDH sans état + XSalsa20-Poly1305 — paire de clés éphémère par message
  Protection locale des clés : IndexedDB enveloppé par AES-GCM sur le Web ; stockage sécurisé du système sur Android/iOS/Windows/macOS
  Les clés privées d'identité et les Sender Keys restent locales et ne sont jamais envoyées au serveur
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

## Modificateur de voix

Les messages vocaux, les appels 1:1 et les appels de groupe supportent la modification de voix en temps réel avec 3 modes sélectionnables :

| Mode | Vitesse | Effet |
|------|---------|-------|
| 🐢 Lent | 0.8x | Voix plus profonde et grave — idéal pour l'anonymat |
| 🔊 Normal | 1.0x | Voix originale, aucun traitement |
| 🐇 Rapide | 1.2x | Voix plus aiguë — amusant et ludique |

**Fonctionnement** : Utilise la Web Audio API pour construire une chaîne de traitement audio (AudioContext → MediaStreamSource → ScriptProcessorNode → MediaStreamDestination) qui ajuste la hauteur/vitesse de l'entrée microphone en temps réel.

- **Messages vocaux** : Sélectionner le mode vocal pendant l'enregistrement. Le fichier `.webm` exporté contient déjà l'effet vocal — les destinataires ne peuvent pas restaurer la voix originale, permettant une messagerie véritablement anonyme
- **Appels 1:1 / Groupe** : Appuyer sur le bouton modificateur de voix pendant un appel pour alterner entre les modes. La piste audio traitée remplace l'originale via `LiveKit LocalAudioTrack.replaceTrack()`

> Aucune configuration côté serveur requise. Le modificateur de voix fonctionne entièrement côté client.

---

## Apparence du texte et chiffrement supplémentaire

Dans **Profil > Confidentialité des messages**, activez un mot de passe supplémentaire pour toutes les conversations de cet appareil. Avant l’envoi, le contenu est chiffré et converti dans l’apparence choisie, puis protégé de nouveau par l’E2EE des conversations privées (X25519 / ML-KEM-768) ou les Sender Keys des groupes. C’est donc une seconde couche au-dessus de l’E2EE existant. Les huit apparences sont : **texte bouddhique, chinois aléatoire, symboles du Yi Jing, hangul, hiéroglyphes égyptiens, cunéiforme, texte des valeurs fondamentales et lettres et chiffres**.

- Le mot de passe n’est ni envoyé ni synchronisé. Les deux correspondants, ou tous les membres d’un groupe, doivent configurer le même mot de passe sur leurs appareils.
- Les apparences de texte n’ont pas besoin d’être identiques. Chaque message transporte l’identifiant de son apparence ; le destinataire reconnaît et décode donc automatiquement celle choisie par l’expéditeur. Par exemple, l’un peut utiliser le texte bouddhique et l’autre le hangul : avec le même mot de passe supplémentaire, tous deux déchiffrent normalement. Le réglage de chacun détermine uniquement l’apparence du texte chiffré qu’il envoie.
- Si les mots de passe diffèrent, l’E2EE et la livraison fonctionnent toujours, mais seul le texte chiffré stylisé est visible et le texte original reste illisible.
- Le mot de passe comporte au moins huit caractères et reste en mémoire uniquement pendant le déverrouillage. Seuls le sel et le vérificateur sont conservés localement.
- Verrouillez immédiatement ou automatiquement **5 / 15 / 30 / 60 minutes** après le passage en arrière-plan. Verrouillé, seul le texte chiffré stylisé apparaît.
- La désactivation exige toujours de saisir à nouveau le mot de passe correct, même si la fonction est déverrouillée.
- L’apparence du texte est une assurance supplémentaire au-dessus de l’E2EE ; elle **ne le remplace pas, ne le contourne pas et ne le dégrade pas**.

---

## Variables d'environnement
| Variable | Description | Défaut |
|----------|-------------|--------|
| `PORT` | Port du serveur | `3000` |
| `JWT_SECRET` | Clé de signature JWT (**changer en production**) | dev_secret |
| `DB_HOST` / `DB_PASS` / `DB_NAME` | Connexion MySQL | — |
| `REDIS_HOST` / `REDIS_PASS` | Connexion Redis | — |
| `UPLOAD_DIR` | Répertoire local persistant des fichiers | `./uploads` |
| `CHAT_FILE_RETENTION_DAYS` | Conservation des pièces jointes ; `0` désactive le nettoyage | `14` |
| `R2_*` | Migration R2 héritée uniquement ; non prédéfini dans les modèles, à fournir manuellement pendant la migration puis à supprimer | — |
| `LIVEKIT_URL` | URL WebSocket publique LiveKit pour tous les appels | — |
| `LIVEKIT_API_KEY` | Clé API partagée par le serveur et LiveKit | — |
| `LIVEKIT_API_SECRET` | Secret API partagé par le serveur et LiveKit | — |
| `FCM_PROJECT_ID` | ID du projet Firebase (optionnel, Capacitor Android) | — |
| `FCM_CLIENT_EMAIL` | Email du compte de service Firebase (optionnel) | — |
| `FCM_PRIVATE_KEY` | Clé privée du compte de service Firebase (optionnel, supporte l'échappement `\n` et les sauts de ligne réels ; voir ci-dessous) | — |
| `FCM_RELAY_SECRET` | Secret du relay push FCM (optionnel, configurer sur l'hôte relay pour activer le endpoint) | — |
| `FCM_RELAY_URL` | URL du relay push FCM (optionnel, les serveurs auto-hébergés pointent vers l'hôte relay) | — |
| `FCM_RELAY_KEY` | Clé d'authentification du relay push FCM (optionnel, doit correspondre au `FCM_RELAY_SECRET` de l'hôte relay) | — |
| `NTFY_BASE_URL` | URL du serveur ntfy (optionnel, utilise le service public ntfy.sh par défaut) | `https://ntfy.sh` |
| `NTFY_TOKEN` | Jeton d'authentification ntfy (optionnel, pour les serveurs auto-hébergés) | — |
| `APNS_TEAM_ID` | Apple Developer Team ID (optionnel, push natif iOS) | — |
| `APNS_KEY_ID` | ID de clé d'authentification APNS (optionnel) | — |
| `APNS_PRIVATE_KEY` | Contenu de la clé privée .p8 APNS (optionnel, supporte l'échappement `\n`) | — |
| `APNS_BUNDLE_ID` | iOS App Bundle Identifier (optionnel) | — |
| `APNS_SANDBOX` | Mode sandbox APNS (optionnel, `true` pour développement/TestFlight) | `false` |
| `APNS_RELAY_SECRET` | Secret du relay push (optionnel, configurer sur l'hôte relay pour activer le endpoint) | — |
| `APNS_RELAY_URL` | URL du relay push (optionnel, les serveurs auto-hébergés pointent vers l'hôte relay) | — |
| `APNS_RELAY_KEY` | Clé d'authentification du relay push (optionnel, doit correspondre au `APNS_RELAY_SECRET` de l'hôte relay) | — |
| `TELEGRAM_BOT_TOKEN` | Telegram Bot Token (optionnel) | — |
| `STICKER_PACKS` | Packs de stickers personnalisés (optionnel, `nom:label`) | 13 packs intégrés par défaut |
| `ADMIN_PATH` | Chemin URL du panneau d'administration | `/admin` |
| `ADMIN_PASSWORD` | Mot de passe du panneau d'administration (**changer en production**) | `admin123` |

### Gestion des sauts de ligne de la clé privée FCM

Le champ `private_key` dans le JSON du compte de service Firebase contient une clé privée RSA au format PEM, qui nécessite des **sauts de ligne réels** (`\n`, ASCII 0x0A) entre chaque ligne de 64 caractères. Cependant, de nombreuses plateformes de déploiement (Railway, Docker) stockent les variables d'environnement sous forme de chaînes sur une seule ligne, convertissant `\n` en la séquence littérale de deux caractères `\` + `n`.

**C'est la cause la plus fréquente d'échec des notifications push FCM** — le parseur PEM échoue silencieusement et aucune notification push n'est envoyée, sans journaux d'erreur.

**Le serveur gère cela automatiquement** : `fcm.rs` normalise les séquences littérales `\n` en sauts de ligne réels avant l'analyse. Les deux formats fonctionnent :

- **Ligne unique (recommandé pour les plateformes cloud)** : Coller la valeur brute de `private_key` du fichier JSON avec les échappements `\n` :
  ```
  FCM_PRIVATE_KEY=-----BEGIN PRIVATE KEY-----\nMIIEvQ...\n-----END PRIVATE KEY-----\n
  ```

- **Multi-lignes (pour les fichiers .env)** : Envelopper le contenu PEM complet entre guillemets avec des sauts de ligne réels :
  ```
  FCM_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----
  MIIEvQ...
  -----END PRIVATE KEY-----"
  ```

| Plateforme | Format recommandé | Notes |
|------------|-------------------|-------|
| **Docker / docker-compose** | Les deux | Utiliser la syntaxe YAML `\|` pour multi-lignes ; ligne unique dans `.env` |
| **Railway / Docker** | Ligne unique (`\n` échappé) | Les champs de saisie ne supportent généralement pas les sauts de ligne réels |
| **Fichier .env Linux** | Multi-lignes (entre guillemets) | S'assurer que les guillemets sont correctement fermés |

**Dépannage** : Si les variables FCM sont configurées mais que le push Android ne fonctionne pas, vérifier les journaux du serveur :
- `[FCM] No access token available` → Erreur de format de clé privée (problème de saut de ligne)
- `[FCM] ✅ Push sent to user xxx` → L'envoi FCM fonctionne, le problème est côté client
- Aucun journal FCM → `FCM_PROJECT_ID` non configuré ou aucun token dans la table `fcm_tokens`

### Push ntfy (Appareils Android chinois sans Google Services)

Pour les appareils Android sans Google Mobile Services (Huawei, Xiaomi, OPPO, vivo, etc.), PaperPhonePlus supporte les notifications push via [ntfy](https://ntfy.sh).

**Configuration par défaut (zéro configuration)** : Utilise le service public ntfy.sh. Aucune configuration supplémentaire nécessaire.

**Configuration optionnelle** (pour les serveurs ntfy auto-hébergés) :

```env
NTFY_BASE_URL=https://your-ntfy-server.com
NTFY_TOKEN=your_optional_auth_token
```

**Procédure de configuration utilisateur** :
1. Installer l'application ntfy ([Google Play](https://play.google.com/store/apps/details?id=io.heckel.ntfy) / [F-Droid](https://f-droid.org/packages/io.heckel.ntfy/) / [Téléchargement direct](https://ntfy.sh))
2. Ouvrir les Paramètres de PaperPhonePlus et trouver la carte « ntfy Push »
3. Copier le nom du topic affiché et s'y abonner dans l'application ntfy
4. Appuyer sur « Enregistrer Push » pour terminer l'inscription

> **Note de sécurité** : Les notifications ntfy contiennent les titres et résumés en texte brut (pas le contenu réel du message). Pour une sécurité renforcée, envisagez d'auto-héberger un serveur ntfy.

### Push APNS (App native iOS)

APNS (Apple Push Notification Service) envoie des notifications push aux apps iOS natives construites avec Capacitor. Deux options de configuration sont disponibles :

#### Option A : Configuration directe (Serveur du développeur de l'app)

1. Se connecter à [Apple Developer](https://developer.apple.com/account) → **Certificates, Identifiers & Profiles** → **Keys**
2. Cliquer sur **+** pour créer une nouvelle Key → cocher **Apple Push Notifications service (APNs)** → Register
3. **Télécharger le fichier `.p8`** (⚠️ ne peut être téléchargé qu'une seule fois !) et noter le **Key ID**
4. Noter votre **Team ID** depuis la page de membre Apple Developer (10 caractères alphanumériques)
5. Ajouter à `.env` :

```env
APNS_TEAM_ID=AB12CD34EF
APNS_KEY_ID=LH4Z9YN3P7
APNS_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----\nMIGTAgEA...(contenu du fichier .p8)...\n-----END PRIVATE KEY-----"
APNS_BUNDLE_ID=com.yourcompany.paperphoneplus
APNS_SANDBOX=false
```

> `APNS_SANDBOX` : Définir à `true` pour les builds de développement/TestFlight, `false` pour la production App Store.

#### Option B : Via Push Relay (Serveurs auto-hébergés)

Si vous utilisez l'app iOS de quelqu'un d'autre (ex. téléchargée depuis l'App Store), vous n'avez pas les identifiants Apple du développeur et ne pouvez pas envoyer de pushes APNS directement. Utilisez le **Push Relay** à la place.

**Fonctionnement :**

```
┌──────────────────────┐       ┌─────────────────────────┐       ┌─────────┐
│  Serveur              │  HTTP  │  Serveur du              │  APNS  │  Apple  │
│  auto-hébergé         │──────→│  développeur             │──────→│  ──→ 📱 │
│  (sans creds Apple)   │       │  (a .p8 Key + Relay)     │       └─────────┘
│  APNS_RELAY_URL=...   │       │  APNS_TEAM_ID=...        │
│  APNS_RELAY_KEY=...   │       │  APNS_RELAY_SECRET=...   │
└──────────────────────┘       └─────────────────────────┘
```

**Étape 1 : Le développeur de l'app active le endpoint Relay**

Sur le serveur du développeur de l'app (qui possède déjà les identifiants APNS), configurer un secret relay :

```env
# .env du serveur du développeur (a déjà APNS_TEAM_ID etc.)
APNS_RELAY_SECRET=un_long_secret_partagé_aléatoire
```

Cela active automatiquement le endpoint de relay push à `POST /api/push-relay/apns`.

**Étape 2 : L'utilisateur auto-hébergé configure le Relay**

Les serveurs auto-hébergés n'ont besoin que de deux variables — **aucun identifiant Apple requis** :

```env
# .env du serveur auto-hébergé
APNS_RELAY_URL=https://app-developer-server.com
APNS_RELAY_KEY=le_secret_partagé_de_l_étape_1
```

**Fonctionnement :**
1. Le serveur auto-hébergé reçoit un message hors ligne → interroge la table locale `apns_tokens` pour les tokens d'appareils iOS de l'utilisateur
2. Envoie les tokens d'appareils + titre/contenu push via HTTP POST au Relay
3. Le Relay valide la clé, puis envoie à Apple en utilisant ses propres identifiants APNS
4. Le Relay retourne une liste de tokens obsolètes ; le serveur auto-hébergé nettoie automatiquement sa base de données locale

> **Priorité** : Identifiants APNS locaux → Push Relay → Ignorer (silencieux). Si les deux sont configurés, la connexion directe locale a la priorité.

> **Note de sécurité** : Le relay ne transmet que les titres et résumés des notifications push (ex. « Quelqu'un vous a envoyé un message »), pas le contenu réel du message. Les tokens d'appareils ne peuvent pas être utilisés pour lire les données des utilisateurs.

### Native Push Relay



**Le développeur de l'app** active les endpoints relay sur son serveur :

```env
# .env du serveur du développeur
APNS_RELAY_SECRET=une_longue_chaîne_aléatoire
FCM_RELAY_SECRET=une_longue_chaîne_aléatoire
```

**Les utilisateurs auto-hébergés** n'ont besoin que de l'URL et la clé du relay — **aucun identifiant de service push requis** :

```env
# .env du serveur auto-hébergé
# APNS (push natif iOS)
APNS_RELAY_URL=https://app-developer-server.com
APNS_RELAY_KEY=secret_partagé

# FCM (push natif Android)
FCM_RELAY_URL=https://app-developer-server.com
FCM_RELAY_KEY=secret_partagé

```

> **Priorité** : Identifiants locaux → Push Relay → Ignorer (silencieux). Si les deux sont configurés, la connexion directe locale a la priorité.

---

## Push Relay officiel

Les opérateurs de serveurs auto-hébergés peuvent utiliser le relay push officiel pour activer les notifications push iOS/Android sans configurer d'identifiants push :

```env
# 2026-05-18
APNS_RELAY_URL=https://619.chat
APNS_RELAY_KEY=EzmpqftbsENaRUO6BTABxLV96q7RuEDyokXJr1DWdDjL54cLg7yXVUQqydCQvxrX
FCM_RELAY_URL=https://619.chat
FCM_RELAY_KEY=EzmpqftbsENaRUO6BTABxLV96q7RuEDyokXJr1DWdDjL54cLg7yXVUQqydCQvxrX
```

Ajoutez ces lignes au fichier `.env` de votre serveur auto-hébergé.

---

## Licence

Ce projet est distribué sous la [GNU Affero General Public License v3.0 (AGPL-3.0)](LICENSE).
