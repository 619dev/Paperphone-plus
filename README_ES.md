🌐 **Otros idiomas:** [中文](README.md) · [English](README_EN.md) · [日本語](README_JA.md) · [한국어](README_KO.md) · [Français](README_FR.md) · [Deutsch](README_DE.md) · [Русский](README_RU.md)

Una aplicación de mensajería instantánea cifrada de extremo a extremo, estilo WeChat, con cifrado ECDH + XSalsa20-Poly1305 sin estado por mensaje, videollamadas en tiempo real, almacenamiento local persistente, soporte multilingüe y clientes nativos para Android, iOS, Windows y macOS.

[![Rust](https://img.shields.io/badge/Rust-stable-orange)](#) [![React](https://img.shields.io/badge/React-19-blue)](#) [![TypeScript](https://img.shields.io/badge/TypeScript-5.7-blue)](#) [![MySQL](https://img.shields.io/badge/MySQL-8.0-blue)](#) [![Redis](https://img.shields.io/badge/Redis-7.x-red)](#) [![WebRTC](https://img.shields.io/badge/WebRTC-LiveKit%20SFU-orange)](#) [![License: AGPL v3](https://img.shields.io/badge/License-AGPL%20v3-blue.svg)](LICENSE)


[![Version](https://img.shields.io/badge/Versión-2.8.4-orange)](client/package.json) [![Server](https://img.shields.io/badge/Server-2.8.5-blue)](server/Cargo.toml)

**Servidor 2.8.5** En Usuarios, el administrador puede restablecer las claves de una cuenta. Instala el cliente de esta revisión, inicia sesión en un solo dispositivo de confianza y verifica los contactos de nuevo. Los mensajes antiguos podrían quedar ilegibles. [↗](DEPLOY_EN.md)

**2.8.4** Las llamadas de voz y vídeo y las reuniones de grupo del servidor local requieren cifrado de extremo a extremo. Actualiza los clientes y el servidor a la vez. Sin cifrado, la llamada se interrumpe. [LiveKit](MEETING_DEPLOYMENT.md)

**2.8.3** Toca el nombre en Contactos o el título del chat para ver la foto, el apodo, la dirección completa y el estado de conexión. Puedes guardar una nota, enviar mensajes, verificar la identidad, comparar números de seguridad o eliminar al amigo. Las llamadas solo están disponibles en el mismo servidor. Actualiza ambos servidores y clientes a la versión 2.8.3. La nota se guarda en tu servidor y no se envía a la otra persona. Solo los amigos del mismo servidor pueden ver los Momentos.

**2.8.2** Los chats entre servidores usan la misma pantalla que los locales. Puedes citar mensajes, descargar varios adjuntos y enviar stickers, fotos, vídeos, mensajes de voz y archivos. La barra inferior se oculta en el chat. Las llamadas de voz y vídeo solo funcionan en el mismo servidor. Actualiza ambos clientes y servidores a 2.8.2 para sincronizar las confirmaciones de lectura, el indicador de escritura y el plazo de borrado automático. Cada adjunto cifrado admite hasta 64 MiB.

<details>
<summary>2.6.7–2.8.0</summary>

**2.8.0** revisa los vídeos locales de la cronología, completa las portadas ausentes y retira las negras. El servidor y el cliente prueban fotogramas posteriores. Si no encuentran uno utilizable, se muestra el marcador de vídeo.

**Servidor 2.7.9** añade las portadas de vídeo que faltan y sustituye las portadas negras. Si el primer fotograma es negro, prueba puntos posteriores al azar y, si hace falta, recorre el vídeo de forma secuencial durante un tiempo limitado.

**Servidor 2.7.8** añade el mantenimiento de la cronología al panel de administración. Permite completar las portadas que faltan en vídeos almacenados localmente y permitir o bloquear todas las publicaciones locales existentes en cronologías federadas. El panel está disponible en ocho idiomas. Compartir requiere activar la publicación federada en el servidor.

**Cliente 2.7.8** activa por defecto la publicación en cronologías federadas cuando el servidor la permite. Desmarca la casilla para publicar solo en este servidor. Si la apariencia del texto está activada y bloqueada, el perfil resalta en rojo la privacidad de los mensajes. Puedes cerrar el aviso o desactivarlo para futuras visitas.

**2.7.7** Al volver de una publicación, recuperas tu posición en la cronología. Los vídeos se descargan al abrir la publicación. Las listas y los detalles se reutilizan durante cinco minutos y puedes actualizarlos manualmente. Los archivos en caché siguen disponibles al reconectar. Ya no se solicita la contraseña al iniciar la aplicación. Desbloquea la apariencia del texto en «Privacidad de los mensajes».

**2.7.2** La administración habilita las fuentes de la cronología y el cliente las muestra automáticamente. Busca `bob1@example.com` en Contactos y envía una solicitud de amistad. Tras la aceptación, puedes intercambiar mensajes privados de texto con cifrado de extremo a extremo. Los propietarios pueden invitar a amistades de otros servidores o generar un código QR federado. Todos usan el chat de grupo existente y una lista compartida de hasta 2000 miembros. Las imágenes, los videos, los mensajes de voz y los archivos se cifran antes de subirlos. Las llamadas de voz y video se limitan a los miembros locales. [Guía de despliegue en inglés](DEPLOY_EN.md#federated-friends-and-groups)

**2.6.8** La interfaz compartida usa iconos de Lucide para la verificación mutua de identidad, el estado de los mensajes de grupo, las llamadas, el escaneo de códigos QR y los ajustes. El chat conserva los emojis, los emojis recientes y los stickers.

**2.6.7**: En Perfil → Eliminación de la cuenta puedes elegir que la cuenta se elimine tras 3 meses, 6 meses, 1 año, 2 años o 3 años sin iniciar sesión. El plazo predeterminado es de 1 año y se reinicia con cada inicio de sesión correcto. En la misma página puedes confirmar la eliminación inmediata con tu contraseña.

En la pantalla de inicio de sesión, «¿Olvidaste tu contraseña?» permite establecer una nueva contraseña con tu nombre de usuario y el código de seis dígitos de tu aplicación de autenticación. La recuperación requiere haber activado previamente la autenticación de dos factores. Al restablecer la contraseña se cierran las sesiones existentes.

</details>

[![Google Play](https://img.shields.io/badge/Google%20Play-Descargar-green?logo=google-play)](https://play.google.com/store/apps/details?id=com.fm619.paperphoneplus)
[![F-Droid](https://img.shields.io/badge/F--Droid-Descargar-1976D2?logo=f-droid)](https://f-droid.org/zh_Hans/packages/com.fm619.paperphoneplus/)
[![App Store](https://img.shields.io/badge/App%20Store-Descargar-blue?logo=apple)](https://apps.apple.com/us/app/paperphoneplus/id6769265178)
[![Windows](https://img.shields.io/badge/Windows-Cliente-blue?logo=windows)](https://github.com/619dev/ppp-win/releases)
[![Mac](https://img.shields.io/badge/Mac-Cliente-black?logo=apple)](https://github.com/619dev/ppp-mac/releases)

---

<details>
<summary>📸 Capturas de pantalla (haga clic para expandir)</summary>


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

## Características
| Característica | Descripción |
|----------------|-------------|
| 🔐 Cifrado de extremo a extremo | Los mensajes privados usan X25519 para el intercambio de claves y firmas Ed25519. Compara los números de seguridad por un canal de confianza. |
| 🗝️ Cifrado de conocimiento cero | Para las conversaciones cifradas, el servidor almacena texto cifrado, aunque sigue procesando los metadatos esenciales de cuenta, contactos/grupos, enrutamiento y notificaciones push. Las claves privadas de identidad y las Sender Keys permanecen locales: Web usa IndexedDB protegido con AES-GCM, mientras que Android, iOS, Windows y macOS usan el almacenamiento seguro del sistema operativo |
| 🎭 Aspecto del texto y cifrado adicional | En Perfil > Privacidad de los mensajes, establece una contraseña adicional para todos los chats de este dispositivo y muestra el contenido con uno de ocho aspectos; admite bloqueo manual y automático |
| 📹 Llamadas de vídeo y voz | SFU LiveKit para llamadas 1:1 y reuniones (hasta 100 participantes), silenciar a todos y modo clase |
| 🎙️ Modificador de voz | Efectos de voz en tiempo real para mensajes de voz, llamadas 1:1 y llamadas grupales — 3 modos (0.8x grave / 1.0x normal / 1.2x agudo), basado en Web Audio API |
| 📱 Persistencia de sesión | Tokens de acceso de 30 minutos con sesiones de actualización de dispositivo de 90 días; recupera cambios de red, IP, VPN o proxy sin pedir la contraseña |
| 📨 Sincronización fiable de mensajes | Heartbeat bidireccional, detección de conexiones semimuertas, bandeja de salida persistente, IDs idempotentes y recuperación por cursor de secuencia del servidor |
| 📴 Acceso sin conexión | Caché aislada por cuenta para contactos, grupos, hasta 2.000 mensajes por conversación, Momentos, Línea de tiempo y multimedia; los envíos sin conexión se reintentan automáticamente |
| 🔎 Búsqueda Unicode de amigos | La protección de composición IME, normalización NFC y codificación UTF-8 permiten buscar de forma fiable nombres de usuario y apodos chinos |
| 👥 Chat grupal | Hasta 2000 miembros. Los mensajes se firman y cifran con Sender Key. Las claves se renuevan al cambiar los miembros. |
| 👫 Sistema de amigos | Las solicitudes de amistad requieren aprobación con hasta 512 caracteres de mensaje; apodos personalizados; agrupación por etiquetas |
| ⏱️ Eliminación automática de mensajes | 5 niveles (nunca / 1 día / 3 días / 1 semana / 1 mes), configurable por ambas partes en DMs, solo por el propietario en grupos |
| 🔔 Native push notifications | FCM + ntfy + APNS for Android and iOS clients |
| 🌐 Multilingüe | Chino, inglés, japonés, coreano, francés, alemán, ruso, español — detección automática + cambio manual |
| 📱 Cliente iOS nativo | Se conecta al backend autoalojado |
| 📱 App nativa Android | Disponible en [Google Play](https://play.google.com/store/apps/details?id=com.fm619.paperphoneplus) y [F-Droid](https://f-droid.org/zh_Hans/packages/com.fm619.paperphoneplus/), con soporte de notificaciones push FCM |
| 📱 App nativa iOS | Disponible en [App Store](https://apps.apple.com/us/app/paperphoneplus/id6769265178), con soporte de notificaciones push APNS |
| 🖥️ Cliente de escritorio Windows | Aplicación de escritorio Windows nativa, [descargar aquí](https://github.com/619dev/ppp-win/releases) |
| 🍎 Cliente de escritorio Mac | Aplicación de escritorio Mac nativa, [descargar aquí](https://github.com/619dev/ppp-mac/releases) |
| 💬 Mensajería enriquecida | Texto, imágenes, video, archivos de documentos, mensajes de voz, 200+ emojis, paquetes de stickers de Telegram, confirmaciones de lectura, indicadores de escritura |
| 📤 Subida de archivos | Hasta 500 MB; multimedia social permanente y adjuntos de chat con caducidad |
| 🌐 Momentos | Feed social estilo WeChat: texto + hasta 9 fotos o 1 video (≤ 10 min), likes, comentarios, visibilidad por etiquetas |
| 👤 Perfil de usuario | Página de perfil de contacto con controles de privacidad bidireccionales de Momentos |
| 📰 Línea de tiempo | Feed público estilo Xiaohongshu — diseño masonry de dos columnas, publicaciones anónimas, likes y comentarios |
| 🏷️ Etiquetas de amigos | Asignar múltiples etiquetas a amigos (paleta de 12 colores), filtrar contactos por etiqueta |
| 🗂️ Almacenamiento local | Volumen persistente con directorios permanentes y temporales separados |
| 🔑 Autenticación de dos factores (2FA) | TOTP compatible con Google Authenticator, 8 códigos de recuperación, obligatorio al iniciar sesión |
| 📷 Escanear y compartir código QR | Escanear códigos QR para agregar amigos o unirse a grupos con expiración configurable |
| 🏗️ Self-hosting | Deploy the backend with Docker Compose; connect using an official native client |
| 🌐 Configuración de proxy | Soporte de proxy SOCKS5 / HTTP / HTTPS — configurable en páginas de inicio de sesión y ajustes con dirección del servidor, puerto, usuario y contraseña para entornos de red restringidos |
| 🛡️ Moderación de contenido | Reportes de usuarios (6 categorías) + bloqueo de usuarios (oculta instantáneamente publicaciones/mensajes) + Términos de uso (EULA) |
| 🔧 Panel de administración | Dashboard de administración web integrado (`/admin`, ruta configurable), protegido por contraseña, revisar reportes, eliminar contenido infractor, banear usuarios — 8 idiomas |

---

## Registro de cambios

El historial completo de versiones se trasladó a [changelog.md](changelog.md).

---

## Recuperación de sesión y fiabilidad de mensajes

PaperPhonePlus separa el estado local de la cuenta, la conexión en tiempo real y la sincronización de mensajes. Un WebSocket abierto no se considera utilizable hasta recibir `auth_ok`. Los heartbeats bidireccionales `ping/pong` detectan conexiones semimuertas por cambios de VPN/IP, transiciones Wi-Fi/móvil o suspensión de la aplicación.

- Los tokens de acceso duran 30 minutos. Los tokens de actualización del dispositivo duran 90 días y se prolongan durante el uso activo, permitiendo renovar la sesión sin contraseña.
- Los dispositivos conectados con una versión anterior se actualizan automáticamente mientras su token siga vigente. Si ya caducó, se requiere un último inicio de sesión manual.
- Cada mensaje saliente tiene una `client_msg_id` estable. Los mensajes sin ACK permanecen en la bandeja de salida local persistente y se reintentan con el mismo ID; una restricción única evita duplicados.
- Cada mensaje almacenado tiene una `server_seq` creciente. El cliente recupera por cursor los mensajes faltantes tras autenticarse, reconectarse o volver al primer plano.
- El cierre de sesión explícito y la revocación del dispositivo invalidan la sesión duradera. Los fallos de transporte y cambios de IP normales no la eliminan.

> [!IMPORTANT]
> En una actualización, despliegue primero el servidor y después los clientes. El servidor aplica y verifica automáticamente la migración de fiabilidad y no arranca si faltan columnas críticas. Haga una copia de seguridad de MySQL antes de actualizar producción.

---

## Stack tecnológico
```
Backend (server/)
  Rust (Axum 0.8) — Framework web asíncrono de alto rendimiento
  sqlx + MySQL 8.0 — Persistencia de usuarios/mensajes
  deadpool-redis + Redis 7 — Presencia en línea + enrutamiento entre nodos
  aws-sdk-s3 — solo para migración de solo lectura desde Cloudflare R2 heredado
  Autenticación argon2 + jsonwebtoken

Shared frontend source (client/, not deployed independently)
  React 19 + TypeScript + Vite 6
  Gestión de estado Zustand
  libsodium-wrappers-sumo (WebAssembly — Curve25519 / XSalsa20-Poly1305)
  WebRTC API — videollamadas / llamadas de voz
  Web Audio API — modificador de voz en tiempo real (cadena de audio ScriptProcessorNode)

Capa criptográfica
  ECDH sin estado + XSalsa20-Poly1305 — par de claves efímero por mensaje
  Protección local de claves: IndexedDB protegido con AES-GCM en Web; almacenamiento seguro del sistema en Android/iOS/Windows/macOS
  Las claves privadas de identidad y las Sender Keys permanecen locales y nunca se envían al servidor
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

## Modificador de voz

Los mensajes de voz, las llamadas 1:1 y las llamadas grupales admiten modificación de voz en tiempo real con 3 modos seleccionables:

| Modo | Velocidad | Efecto |
|------|-----------|--------|
| 🐢 Lento | 0.8x | Voz más profunda y grave — ideal para anonimato |
| 🔊 Normal | 1.0x | Voz original, sin procesamiento |
| 🐇 Rápido | 1.2x | Voz más aguda — divertida y juguetona |

**Cómo funciona**: Utiliza la Web Audio API para construir una cadena de procesamiento de audio (AudioContext → MediaStreamSource → ScriptProcessorNode → MediaStreamDestination) que ajusta el tono/velocidad de la entrada del micrófono en tiempo real.

- **Mensajes de voz**: Seleccionar el modo de voz durante la grabación. El archivo `.webm` exportado ya contiene el efecto de voz — los destinatarios no pueden restaurar la voz original, permitiendo mensajería verdaderamente anónima
- **Llamadas 1:1 / Grupales**: Tocar el botón de modificador de voz durante una llamada para alternar entre modos. La pista de audio procesada reemplaza la original mediante `LiveKit LocalAudioTrack.replaceTrack()`

> No se requiere configuración del lado del servidor. El modificador de voz funciona completamente en el lado del cliente.

---

## Aspecto del texto y cifrado adicional

En **Perfil > Privacidad de los mensajes**, puedes activar una contraseña adicional para todos los chats de este dispositivo. Antes de enviar, el contenido se cifra y se convierte al aspecto elegido; después vuelve a protegerse con el E2EE del chat privado (X25519 / ML-KEM-768) o las Sender Keys del grupo. Es una segunda capa de protección sobre el E2EE existente. Puedes elegir **texto budista, chino aleatorio, símbolos del I Ching, hangul, jeroglíficos egipcios, cuneiforme, texto de valores fundamentales o letras y números**.

- La contraseña nunca se sube ni se sincroniza. Ambos participantes del chat privado, o todos los miembros del grupo, deben configurar la misma contraseña.
- Los aspectos de texto no tienen que coincidir. Cada mensaje incluye el identificador de su aspecto, por lo que el receptor reconoce y decodifica automáticamente el aspecto elegido por el remitente. Por ejemplo, una persona puede usar texto budista y la otra hangul; con la misma contraseña adicional, ambas pueden descifrar normalmente. La configuración de cada persona solo determina el aspecto del texto cifrado que envía.
- Si las contraseñas son distintas, el E2EE y la entrega siguen funcionando, pero solo se muestra el texto cifrado con el aspecto elegido y no puede leerse el original.
- La contraseña debe tener al menos ocho caracteres y solo permanece en memoria mientras está desbloqueada. Localmente solo se guardan la sal y el verificador.
- Bloquea de inmediato o automáticamente **5 / 15 / 30 / 60 minutos** después de pasar a segundo plano. Bloqueado, solo se muestra el texto cifrado con el aspecto elegido.
- Desactivar el cifrado adicional siempre exige volver a introducir la contraseña correcta, incluso si está desbloqueado.
- El aspecto del texto es una protección adicional sobre el E2EE; **no lo sustituye, evita ni degrada**.

---

## Variables de entorno
| Variable | Descripción | Predeterminado |
|----------|-------------|----------------|
| `PORT` | Puerto del servidor | `3000` |
| `JWT_SECRET` | Clave de firma JWT (**cambiar en producción**) | dev_secret |
| `DB_HOST` / `DB_PASS` / `DB_NAME` | Conexión MySQL | — |
| `REDIS_HOST` / `REDIS_PASS` | Conexión Redis | — |
| `UPLOAD_DIR` | Directorio local persistente de archivos | `./uploads` |
| `CHAT_FILE_RETENTION_DAYS` | Retención de adjuntos de chat; `0` desactiva la limpieza | `14` |
| `R2_*` | Solo para migrar R2 heredado; ya no se incluye en plantillas, configúrelo manualmente durante la migración y elimínelo después | — |
| `LIVEKIT_URL` | URL WebSocket pública de LiveKit para todas las llamadas | — |
| `LIVEKIT_API_KEY` | Clave API compartida por el servidor y LiveKit | — |
| `LIVEKIT_API_SECRET` | Secreto API compartido por el servidor y LiveKit | — |
| `FCM_PROJECT_ID` | ID del proyecto Firebase (opcional, Capacitor Android) | — |
| `FCM_CLIENT_EMAIL` | Email de la cuenta de servicio Firebase (opcional) | — |
| `FCM_PRIVATE_KEY` | Clave privada de la cuenta de servicio Firebase (opcional, soporta tanto escape `\n` como saltos de línea reales; ver abajo) | — |
| `FCM_RELAY_SECRET` | Secreto del relay push FCM (opcional, configurar en el host relay para habilitar endpoint) | — |
| `FCM_RELAY_URL` | URL del relay push FCM (opcional, servidores auto-hospedados apuntan al host relay) | — |
| `FCM_RELAY_KEY` | Clave de autenticación del relay push FCM (opcional, debe coincidir con `FCM_RELAY_SECRET` del host relay) | — |
| `NTFY_BASE_URL` | URL del servidor ntfy (opcional, usa ntfy.sh público por defecto) | `https://ntfy.sh` |
| `NTFY_TOKEN` | Token de autenticación ntfy (opcional, para servidores auto-hospedados) | — |
| `APNS_TEAM_ID` | Apple Developer Team ID (opcional, push nativo iOS) | — |
| `APNS_KEY_ID` | ID de clave de autenticación APNS (opcional) | — |
| `APNS_PRIVATE_KEY` | Contenido de clave privada .p8 de APNS (opcional, soporta escape `\n`) | — |
| `APNS_BUNDLE_ID` | iOS App Bundle Identifier (opcional) | — |
| `APNS_SANDBOX` | Modo sandbox APNS (opcional, `true` para desarrollo/TestFlight) | `false` |
| `APNS_RELAY_SECRET` | Secreto del relay push (opcional, configurar en host relay para habilitar endpoint) | — |
| `APNS_RELAY_URL` | URL del relay push (opcional, servidores auto-hospedados apuntan al host relay) | — |
| `APNS_RELAY_KEY` | Clave de autenticación del relay push (opcional, debe coincidir con `APNS_RELAY_SECRET` del host relay) | — |
| `TELEGRAM_BOT_TOKEN` | Telegram Bot Token (opcional) | — |
| `STICKER_PACKS` | Paquetes de stickers personalizados (opcional, `nombre:etiqueta`) | 13 predeterminados integrados |
| `ADMIN_PATH` | Ruta URL del panel de administración | `/admin` |
| `ADMIN_PASSWORD` | Contraseña del panel de administración (**cambiar en producción**) | `admin123` |

### Manejo de saltos de línea en la clave privada FCM

El campo `private_key` en el JSON de la cuenta de servicio de Firebase contiene una clave privada RSA en formato PEM, que requiere **saltos de línea reales** (`\n`, ASCII 0x0A) entre cada línea de 64 caracteres. Sin embargo, muchas plataformas de despliegue (Railway, Docker) almacenan las variables de entorno como cadenas de una sola línea, convirtiendo `\n` en la secuencia literal de dos caracteres `\` + `n`.

**Esta es la causa más común de fallo en las notificaciones push FCM** — el parser PEM falla silenciosamente y no se envían notificaciones push, sin registros de error.

**El servidor maneja esto automáticamente**: `fcm.rs` normaliza las secuencias literales `\n` a saltos de línea reales antes del análisis. Ambos formatos funcionan:

- **Una línea (recomendado para plataformas en la nube)**: Pegar el valor bruto de `private_key` del archivo JSON con escapes `\n`:
  ```
  FCM_PRIVATE_KEY=-----BEGIN PRIVATE KEY-----\nMIIEvQ...\n-----END PRIVATE KEY-----\n
  ```

- **Múltiples líneas (para archivos .env)**: Envolver el contenido PEM completo entre comillas con saltos de línea reales:
  ```
  FCM_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----
  MIIEvQ...
  -----END PRIVATE KEY-----"
  ```

| Plataforma | Formato recomendado | Notas |
|------------|---------------------|-------|
| **Docker / docker-compose** | Ambos | Usar YAML `\|` para múltiples líneas; una línea en `.env` |
| **Railway / Docker** | Una línea (`\n` escapado) | Los campos de entrada normalmente no soportan saltos de línea reales |
| **Archivo .env en Linux** | Múltiples líneas (con comillas) | Asegurarse de que las comillas estén correctamente cerradas |

**Solución de problemas**: Si las variables FCM están configuradas pero el push de Android no funciona, revisar los registros del servidor:
- `[FCM] No access token available` → Error de formato de clave privada (problema de salto de línea)
- `[FCM] ✅ Push sent to user xxx` → El envío FCM funciona, el problema es del lado del cliente
- Sin registros FCM → `FCM_PROJECT_ID` no configurado o no hay token en la tabla `fcm_tokens`

### Push ntfy (Dispositivos Android chinos sin Google Services)

Para dispositivos Android sin Google Mobile Services (Huawei, Xiaomi, OPPO, vivo, etc.), PaperPhonePlus soporta notificaciones push vía [ntfy](https://ntfy.sh).

**Configuración predeterminada (sin configuración)**: Usa el servicio público ntfy.sh. No se necesita configuración adicional.

**Configuración opcional** (para servidores ntfy auto-hospedados):

```env
NTFY_BASE_URL=https://your-ntfy-server.com
NTFY_TOKEN=your_optional_auth_token
```

**Flujo de configuración del usuario**:
1. Instalar la app ntfy ([Google Play](https://play.google.com/store/apps/details?id=io.heckel.ntfy) / [F-Droid](https://f-droid.org/packages/io.heckel.ntfy/) / [Descarga directa](https://ntfy.sh))
2. Abrir Ajustes de PaperPhonePlus y encontrar la tarjeta «ntfy Push»
3. Copiar el nombre del topic mostrado y suscribirse en la app ntfy
4. Tocar «Registrar Push» para completar el registro

> **Nota de seguridad**: Las notificaciones ntfy contienen títulos y resúmenes en texto plano (no el contenido real del mensaje). Para mayor seguridad, considere auto-hospedar un servidor ntfy.

### Push APNS (App nativa iOS)

APNS (Apple Push Notification Service) envía notificaciones push a apps iOS nativas construidas con Capacitor. Hay dos opciones de configuración:

#### Opción A: Configuración directa (Servidor del desarrollador de la app)

1. Iniciar sesión en [Apple Developer](https://developer.apple.com/account) → **Certificates, Identifiers & Profiles** → **Keys**
2. Clic en **+** para crear una nueva Key → marcar **Apple Push Notifications service (APNs)** → Register
3. **Descargar el archivo `.p8`** (⚠️ ¡solo se puede descargar una vez!) y anotar el **Key ID**
4. Anotar su **Team ID** de la página de membresía de Apple Developer (10 caracteres alfanuméricos)
5. Agregar a `.env`:

```env
APNS_TEAM_ID=AB12CD34EF
APNS_KEY_ID=LH4Z9YN3P7
APNS_PRIVATE_KEY="-----BEGIN PRIVATE KEY-----\nMIGTAgEA...(contenido del archivo .p8)...\n-----END PRIVATE KEY-----"
APNS_BUNDLE_ID=com.yourcompany.paperphoneplus
APNS_SANDBOX=false
```

> `APNS_SANDBOX`: Configurar como `true` para compilaciones de desarrollo/TestFlight, `false` para producción en App Store.

#### Opción B: Vía Push Relay (Servidores auto-hospedados)

Si está usando la app iOS de otra persona (ej. descargada del App Store), no tiene las credenciales de Apple del desarrollador y no puede enviar pushes APNS directamente. Use el **Push Relay** en su lugar.

**Cómo funciona:**

```
┌──────────────────────┐       ┌─────────────────────────┐       ┌─────────┐
│  Servidor             │  HTTP  │  Servidor del            │  APNS  │  Apple  │
│  auto-hospedado       │──────→│  desarrollador           │──────→│  ──→ 📱 │
│  (sin creds Apple)    │       │  (tiene .p8 Key + Relay) │       └─────────┘
│  APNS_RELAY_URL=...   │       │  APNS_TEAM_ID=...        │
│  APNS_RELAY_KEY=...   │       │  APNS_RELAY_SECRET=...   │
└──────────────────────┘       └─────────────────────────┘
```

**Paso 1: El desarrollador de la app habilita el endpoint Relay**

En el servidor del desarrollador de la app (que ya tiene credenciales APNS), configurar un secreto relay:

```env
# .env del servidor del desarrollador (ya tiene APNS_TEAM_ID etc.)
APNS_RELAY_SECRET=un_secreto_compartido_largo_aleatorio
```

Esto habilita automáticamente el endpoint de relay push en `POST /api/push-relay/apns`.

**Paso 2: El usuario auto-hospedado configura el Relay**

Los servidores auto-hospedados solo necesitan dos variables — **no se requieren credenciales de Apple**:

```env
# .env del servidor auto-hospedado
APNS_RELAY_URL=https://app-developer-server.com
APNS_RELAY_KEY=el_secreto_compartido_del_paso_1
```

**Cómo funciona:**
1. El servidor auto-hospedado recibe un mensaje offline → consulta la tabla local `apns_tokens` para los tokens de dispositivos iOS del usuario
2. Envía tokens de dispositivo + título/contenido push vía HTTP POST al Relay
3. El Relay valida la clave, luego envía a Apple usando sus propias credenciales APNS
4. El Relay devuelve una lista de tokens obsoletos; el servidor auto-hospedado limpia automáticamente su base de datos local

> **Prioridad**: Credenciales APNS locales → Push Relay → Omitir (silencioso). Si ambos están configurados, la conexión directa local tiene prioridad.

> **Nota de seguridad**: El relay solo transmite títulos y resúmenes de notificaciones push (ej. «Alguien te envió un mensaje»), no el contenido real del mensaje. Los tokens de dispositivo no pueden usarse para leer datos del usuario.

### Native Push Relay



**El desarrollador de la app** habilita los endpoints relay en su servidor:

```env
# .env del servidor del desarrollador
APNS_RELAY_SECRET=una_cadena_larga_aleatoria
FCM_RELAY_SECRET=una_cadena_larga_aleatoria
```

**Los usuarios auto-hospedados** solo necesitan URL y clave del relay — **no se requieren credenciales de servicios push**:

```env
# .env del servidor auto-hospedado
# APNS (push nativo iOS)
APNS_RELAY_URL=https://app-developer-server.com
APNS_RELAY_KEY=secreto_compartido

# FCM (push nativo Android)
FCM_RELAY_URL=https://app-developer-server.com
FCM_RELAY_KEY=secreto_compartido

```

> **Prioridad**: Credenciales locales → Push Relay → Omitir (silencioso). Si ambos están configurados, la conexión directa local tiene prioridad.

---

## Push Relay oficial

Los operadores de servidores auto-hospedados pueden usar el relay push oficial para habilitar notificaciones push iOS/Android sin configurar credenciales push:

```env
# 2026-05-18
APNS_RELAY_URL=https://619.chat
APNS_RELAY_KEY=EzmpqftbsENaRUO6BTABxLV96q7RuEDyokXJr1DWdDjL54cLg7yXVUQqydCQvxrX
FCM_RELAY_URL=https://619.chat
FCM_RELAY_KEY=EzmpqftbsENaRUO6BTABxLV96q7RuEDyokXJr1DWdDjL54cLg7yXVUQqydCQvxrX
```

Agregue estas líneas al archivo `.env` de su servidor auto-hospedado.

---

## Licencia

Este proyecto está licenciado bajo la [GNU Affero General Public License v3.0 (AGPL-3.0)](LICENSE).
