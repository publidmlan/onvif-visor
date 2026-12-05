# Estudio de la cámara Meari Speed B18T

Documento técnico del dispositivo real usado para validar el visor:

| Dato | Valor |
| --- | --- |
| Fabricante | Meari |
| Modelo | Speed B18T |
| Firmware | `firmware-C414B-m_general-6.1.9.20260311` |
| Número de serie | (omitido) |
| Hostname | `Meari` |
| Dirección de prueba | `192.168.1.106` |
| Servicio de dispositivo | `http://192.168.1.106:8000/onvif/device_service` |
| Usuario | `admin` |
| RTSP principal | `rtsp://192.168.1.106:8554/Streaming/Channels/101` |
| RTSP secundario | `rtsp://192.168.1.106:8554/Streaming/Channels/102` |
| Snapshot anunciado | `http://192.168.1.106:8000/snapshot` |

El inventario se obtuvo con `cargo run -p onvif-viewer-core --example probe_capabilities`.
Las pruebas de zoom y PTZ se hicieron con `probe_zoom_step`, `probe_zoom` y `probe_ptz`.

## 1. Servicios ONVIF anunciados

| Servicio | URL | Versión |
| --- | --- | --- |
| Device | `http://192.168.1.106:8000/onvif/device_service` | 2.42 |
| Media | `http://192.168.1.106:8000/onvif/media_service` | 2.42 |
| Events | `http://192.168.1.106:8000/onvif/event_service` | 2.42 |
| PTZ | `http://192.168.1.106:8000/onvif/ptz_service` | 2.42 (PTZ 2.0) |
| Imaging | `http://192.168.1.106:8000/onvif/image_service` | 2.42 |
| Media2 | `http://192.168.1.106:8000/onvif/Media2_service` | 2.42 |

No anuncia **Recording**, **Search**, **Replay**, **Analytics** ni **DeviceIO**. Tampoco
ofrece `GetUsers`, `GetNetworkInterfaces` ni `GetSystemUris` (devuelven
`Action Not Implemented`).

Scopes relevantes: `Profile/Streaming`, `Profile/T`, `video_encoder`, `audio_encoder`,
país `USA`, nombre y hardware `Speed B18T`.

Los scopes ONVIF son URIs y el nombre viaja percent-encoded: el dispositivo anuncia
`onvif://www.onvif.org/name/Speed%20B18T`. El visor decodifica los escapes `%XX` antes de
mostrar el nombre (y migra al arrancar los nombres ya guardados), de modo que la lista muestra
`Speed B18T` y no `Speed%20B18T`. Los `%` que no forman un escape válido se conservan tal cual.

## 2. Perfiles: qué son `PROFILE_000` y `PROFILE_001`

La cámara expone dos perfiles fijos, ambos H.264 Baseline, 20 fps y audio G.711:

| | `PROFILE_000` | `PROFILE_001` |
| --- | --- | --- |
| Nombre | `PROFILE_000` | `PROFILE_001` |
| Token de vídeo | `V_ENC_000` | `V_ENC_001` |
| Resolución | **2304×1296** | **640×360** |
| FPS máximo | 20 | 20 |
| Bitrate máximo | **1280 kbps** | **512 kbps** |
| Calidad de encoder | 4.0 | 3.0 |
| GOP | 80 | 80 |
| PTZ | `PTZ_000` / `NODE_000` | `PTZ_001` / `NODE_001` |
| Stream RTSP | `/Streaming/Channels/101` | `/Streaming/Channels/102` |
| Snapshot | mismo `http://…:8000/snapshot` | mismo |
| Audio | `A_ENC_000` G.711 64 kbps 8 kHz mono | idéntico |

En resumen:

- **`PROFILE_000` es el stream principal**: la imagen grande (2304×1296, ~3,5:2) y el mayor
  bitrate. Es el que da detalle; también el que más ancho de banda y CPU consume al
  decodificarlo y recodificarlo a JPEG.
- **`PROFILE_001` es el substream**: 640×360 y 512 kbps. Se ve más blando, pero llega antes,
  consume menos red y es el más adecuado cuando la fluidez importa más que el detalle.

Ambos perfiles comparten la misma fuente de vídeo (`V_SRC_000`, 2304×1296) y el mismo
encoder de audio (`A_ENC_000`). El perfil no cambia el ángulo de visión: solo la resolución
y el bitrate con que la cámara codifica.

El visor permite cambiar de perfil en caliente. Al hacerlo se vuelve a pedir `GetStreamUri`
y se reinicia el puente MJPEG.

## 3. Vídeo y códecs

- **H.264 Baseline**, sin H.265.
- Resoluciones ofrecidas por el encoder: 2304×1296, 1920×1080, 1536×1536, 1280×720.
- Rango de fps del encoder: 1–30 (configurado a 20).
- GOP: 10–100 (configurado a 80).
- `bitrate_range` no se anuncia, aunque los perfiles fijan 1280 y 512 kbps.
- La fuente de vídeo declara 25 fps y 2304×1296; el encoder limita a 20 fps.
- Multicast anunciado en `239.0.1.0:4000` (auto_start desactivado).
- Transporte RTSP: TCP, RTP/RTSP sobre TCP y multicast disponibles.

En el PC, el flujo real se comprobó con `ffmpeg` y `ffprobe`: el stream 101 entrega H.264
2304×1296 y el 102 entrega H.264 640×360, ambos con audio G.711.

## 4. PTZ

### 4.1 Capacidades

- Dos nodos PTZ (`NODE_000`, `NODE_001`), uno por perfil.
- Espacios soportados: posición, traslación y velocidad, en pan/tilt y zoom.
- Límites de pan/tilt: `[-1, 1]` en ambos ejes.
- Límites de zoom: `[0, 1]`.
- Home soportado (`home_supported: true`), pero `SetHomePosition` responde `Ok` sin cambiarlo:
  `GotoHomePosition` sigue yendo al home de fábrica.
- Hasta **100 presets** por nodo; la lista actual está vacía.
- Comandos auxiliares: ninguno (sin limpiaparabrisas ni lámpara IR por ONVIF).
- `GetStatus` devuelve `Action Not Implemented`: **no hay realimentación de posición ni de
  estado de movimiento**. `move_status` y `status_position` no se anuncian.

### 4.2 Por qué el PTZ era inconsistente

La primera versión usaba `ContinuousMove` seguido de `Stop` tras ~450 ms. Ese diseño depende
del tiempo que tarda el `Stop` en llegar por red: si llega tarde, la cámara gira de más; si
llega pronto, casi no se mueve. El resultado es que un clic movía mucho y el siguiente nada.

La solución implementada es **`RelativeMove` con un paso fijo**:

- Paso fino: `0,02`
- Paso normal: `0,04`
- Paso amplio: `0,08`

Cada pulsación envía un desplazamiento conocido y la cámara lo aplica una sola vez. No hace
falta `Stop` y el movimiento es reproducible. La interfaz lo muestra como una **cruceta**
con `↑ ← HOME → ↓` y un selector de paso.

`HOME` vuelve al preset ONVIF `HOME` si existe; si no, usa `GotoHomePosition` (home de fábrica).
Al no haber `GetStatus`, la app no puede dibujar la posición actual: solo confirma la orden.

El perfil anuncia `home_supported: true`, pero se comprobó con la cámara real que
`SetHomePosition` devuelve `Ok(())` y **no cambia el home**: `GotoHomePosition` sigue yendo al
home de fábrica. Por eso **Guardar HOME** usa `SetPreset` con el nombre `HOME` (reutilizando el
token si ya existe) y **HOME** usa `GotoPreset` con ese token. `GotoPreset` con el nombre en vez
del token devuelve `ter:NoToken`. Escribir el preset altera el estado persistente de la cámara:
solo se hace cuando el usuario pulsa el botón, nunca automáticamente.

### 4.3 Presets

`GetPresets` estaba vacío al empezar, pero el nodo admite hasta 100. El visor crea un único
preset llamado `HOME` (token `PRESET_1` en la cámara de pruebas) para implementar Guardar HOME
y HOME. No ofrece botones para otros presets.

Verificación real: guardar HOME en una posición desplazada, alejar la cámara y volver con HOME
dio SSIM ≈0,991 entre la posición guardada y la vuelta, frente a ≈0,952 respecto al home de
fábrica. Después se restauró el home de fábrica y se dejó el preset `HOME` en esa posición
original (`pan_tilt ≈ (0, 0)`).

## 5. Zoom: qué se probó y qué se puede hacer

### 5.1 Zoom ONVIF

Se probaron `RelativeMove`, `AbsoluteMove` y `ContinuousMove` sobre el eje zoom, con valores
crecientes y decrecientes. La cámara responde `Ok(())` a todas las órdenes, pero **la imagen
no cambia**: al comparar fotogramas antes y después, el SSIM es ≈0,995 y los tamaños JPEG son
casi idénticos. Es decir, el servicio PTZ acepta el comando pero el firmware no mueve ninguna
lente (la Speed B18T no tiene zoom óptico).

Conclusión: **no existe zoom óptico utilizable por ONVIF en este modelo**. Insistir con más
comandos no cambia la imagen.

### 5.2 Zoom digital del visor

Para que el usuario tenga zoom útil, el puente aplica un **recorte central** en `ffmpeg`:

```text
crop=trunc(iw/zoom/2)*2:trunc(ih/zoom/2)*2,scale=…
```

- Rango: `1,00×` a `4,00×`, en pasos de `0,25×`.
- El recorte es central; no sustituye a un zoom óptico y pierde campo de visión.
- Se aplica antes del escalado, así que el detalle visible es el que permite el sensor.
- Al cambiarlo se reinicia el stream MJPEG (nueva clave de `<img>`), igual que la calidad.

La interfaz lo llama **«Zoom visor»** para no confundirlo con el zoom ONVIF.

## 6. Audio

- La cámara anuncia `A_SRC_000` (mono) y `A_ENC_000`: **G.711, 64 kbps, 8 kHz, 1 canal**.
- Está presente en ambos perfiles.
- El WebView no reproduce G.711/RTP directamente. `crates/video` lanza `ffmpeg` contra el RTSP,
  descarta el vídeo y entrega **PCM s16le mono a 48 kHz** en `/audio/{id}` con
  `-fflags nobuffer -flags low_delay -avioflags direct -probesize 32 -analyzeduration 0`.
- La UI no usa `<audio>`: `crates/ui/src/audio.js` alimenta la Web Audio API con
  `AudioBufferSourceNode` y `latencyHint: 'interactive'`. El `AudioContext` se desbloquea con el
  primer `pointerdown`/`keydown`. Si la cola pasa de ~350 ms se vacía y se salta al directo, para
  que la conversación no se oiga con retraso. No hay ningún reproductor visible: solo el botón
  **🔈 Escuchar** / **🔊 Silenciar**.
- Prueba real del endpoint: HTTP 200, primer byte en ~0,011 s y ~89 KB/s (96 000 bytes/s son
  los esperados para PCM 48 kHz/16 bits/mono). En el navegador de prueba, Web Audio quedó en
  `running`, 48 kHz, ~50 ms de adelanto y sin errores de consola.
- El proceso `ffmpeg` se mata al cerrar el stream (`kill_on_drop`); al pulsar Silenciar no queda
  ningún proceso `ffmpeg`.
- No hay audio de vuelta (la cámara no anuncia altavoz por ONVIF). Solo es **escucha**.

## 7. Imagen (Imaging)

`GetImagingSettings` responde y `GetOptions` confirma los rangos:

| Ajuste | Actual | Rango / valores |
| --- | --- | --- |
| Brillo | 50 | 0–100 |
| Saturación | 50 | 0–100 |
| Contraste | 50 | 0–100 |
| Nitidez | 50 | 0–100 |
| IR cut | `AUTO` | sin lista de modos |
| Balance de blancos | `AUTO` | solo `AUTO` |
| Exposición | `AUTO` | solo `AUTO`; tiempo 10–320 000 |
| Ganancia | — | 0–100 |
| WDR | `OFF` | `ON`/`OFF`, nivel 0–100 |
| Compensación de contraluz | `OFF` | `ON`/`OFF` |
| Estabilización | no anunciada | — |
| Enfoque | no anunciado | — |

La app actual **solo lee** estos valores; no los modifica. Añadir controles de brillo,
contraste, WDR o IR sería sencillo con `SetImagingSettings`, pero cambiar la imagen de la
cámara afecta a todos los clientes y conviene hacerlo con cuidado.

## 8. Eventos

- Servicio de eventos disponible.
- Único tema anunciado: `RuleEngine/CellMotionDetector/Motion` (detección de movimiento).
- No anuncia `WSSubscriptionPolicy` ni `WSPullPoint`, por lo que la suscripción estándar
  puede no funcionar; habría que probar `PullMessages` o el `BasicNotificationInterface`.
- La app actual no consume eventos. Implementar detección de movimiento en la UI requeriría
  sondear el servicio o usar el API propietario del fabricante.

## 9. OSD

La cámara expone dos OSD de texto:

| Token | Posición | Fuente | Color | Fondo |
| --- | --- | --- | --- | --- |
| `OSD_000` | (1, 1) | 32 | negro, transparencia 5 | negro, transparencia 3 |
| `OSD_001` | (2, 2) | 16 | negro, transparencia 50 | negro, transparencia 30 |

El texto actual está vacío. `SetOSD`/`CreateOSD` permitirían superponer nombre, fecha u hora
en la imagen de la cámara, pero no están implementados en el visor.

## 10. Almacenamiento, grabación y seguridad

- **Sin Recording/Search/Replay**: la cámara no graba ni reproduce por ONVIF. Cualquier
  grabación tendría que hacerla el visor (por ejemplo, guardar los JPEG o remuxar el RTSP).
- **Sin DeviceIO**: no hay relés ni entradas digitales por ONVIF.
- **Seguridad**: no anuncia TLS 1.1/1.2, ni X.509, SAML, Kerberos, REL ni Dot1X. El acceso es
  HTTP/RTSP sin cifrar; las credenciales viajan en claro por la red local. Es una limitación
  del dispositivo, no del visor.
- **Usuarios**: `GetUsers` no está implementado; la gestión de usuarios se hace en la app del
  fabricante.
- **Firmware**: `SystemBackup`, `SystemLogging` y `FirmwareUpgrade` están anunciados, pero el
  visor no los usa.
- **Red**: sin IPv6, sin DynDNS, sin filtrado IP ni configuración cero.

## 11. Cómo lo resuelve el visor

| Necesidad | Implementación |
| --- | --- |
| Descubrir cámaras | WS-Discovery (`probe`) |
| Vídeo en WebView | RTSP → `ffmpeg` → MJPEG por `127.0.0.1:8787/mjpeg/{id}` |
| Respaldo sin RTSP | Snapshot ONVIF (`GetSnapshotUri`) con Digest/Basic |
| Cambiar de cámara | Sesión ONVIF única; se sustituye al conectar otra |
| Perfil | Selector `PROFILE_000` / `PROFILE_001` con metadatos reales |
| Calidad | 4 presets que ajustan fps, ancho, compresión JPEG y zoom digital |
| Estadísticas | `/stats/{id}` en JSON (fps, tamaño, bitrate, bytes, zoom, error) |
| PTZ | `RelativeMove` por pasos + preset `HOME` (`SetPreset`/`GotoPreset`; fallback a `GotoHomePosition`) |
| Zoom | Digital por recorte central en `ffmpeg` (1×–4×) |
| Audio | G.711 → PCM s16le 48 kHz por `ffmpeg` en `/audio/{id}` + Web Audio API, sin `<audio>` |
| Pantalla completa | `set_fullscreen` + diseño superpuesto; botón o doble clic sobre la imagen |
| Nombres | Decodificación percent-encoding de los scopes ONVIF y migración de `cameras.json` |
| Credenciales | `cameras.json` sin contraseña salvo «Recordar» |

### Presets de calidad

Los presets no cambian el encoder de la cámara: cambian el puente local.

| Preset | FPS | Ancho máximo | JPEG `q:v` | Uso |
| --- | --- | --- | --- | --- |
| Fluido | 20 | 960 | 10 | Máxima fluidez, menos CPU |
| Equilibrado | 15 | 1280 | 8 | Recomendado |
| Alta definición | 10 | 1920 | 6 | Más detalle |
| Nativa | 6 | sin reescalar | 5 | Resolución original |

Combinar `PROFILE_001` (substream 640×360) con «Fluido» da la respuesta más rápida;
`PROFILE_000` (2304×1296) con «Nativa» da la máxima calidad.

Mediciones reales con la Speed B18T (cámara en `192.168.1.106`, `ffmpeg` 9.0.1):

| Combinación | FPS | Resolución | Bitrate MJPEG |
| --- | --- | --- | --- |
| `PROFILE_001` + Fluido | ~19,4 | 960×540 | ~2,5 Mbps |
| `PROFILE_000` + Equilibrado | ~14,3 | 1280×720 | ~3,0 Mbps |

El techo son los **20 fps del encoder de la cámara**. Para acercarse a él, el puente ya no
espera 40 ms entre fotogramas y `ffmpeg` arranca con `-fflags nobuffer -flags low_delay`.
Subir más el `fps` del filtro no crea fotogramas que la cámara no envía.

### Pantalla completa y ventana

- El botón **⛶ Pantalla completa** ocupa la ventana y deja la cruceta, la calidad, el zoom y el
  audio como controles superpuestos; **⤡ Salir** vuelve al tamaño normal.
- **Doble clic sobre la imagen** entra en pantalla completa y, si ya se estaba en ella, sale.
- El menú nativo de la ventana (File/Edit/Window) se elimina con `Config::with_menu(None)`;
  la app tiene su propia cabecera y sus propios controles.
- El título de la ventana y la cabecera son `ONVIF Viewer por dmlan`.

## 12. Limitaciones reales del conjunto

1. **No hay zoom óptico**: el zoom ONVIF responde pero no cambia la imagen; solo existe el
   zoom digital del visor.
2. **No hay estado PTZ**: `GetStatus` no está implementado, así que no se puede mostrar la
   posición ni saber si la cámara sigue moviéndose.
3. **El snapshot HTTP no sirve**: `:8000/snapshot` cierra los GET; por eso el vídeo usa RTSP.
4. **Sin grabación ni reproducción ONVIF**.
5. **Sin TLS**: todo el tráfico es HTTP/RTSP en claro.
6. **Un solo stream activo por cámara**: cada visor lanza su propio `ffmpeg`; varias ventanas
   multiplican el consumo de CPU y red.
7. **Dependencia de `ffmpeg`** para vídeo y audio (o `ONVIF_FFMPEG` con la ruta).
8. **Puerto local fijo 8787**: una segunda instancia no puede enlazarlo.
9. **`SetHomePosition` no funciona** en este firmware: Guardar HOME usa un preset ONVIF.

## 13. Ampliaciones posibles

- **Más presets PTZ**: botones para presets adicionales (ya existe el preset `HOME`).
- **Controles de imagen** (brillo, contraste, WDR, IR) con `SetImagingSettings`.
- **Detección de movimiento** vía el tema `CellMotionDetector/Motion`.
- **OSD de nombre/fecha** con `SetOSD`.
- **Grabación local**: guardar MJPEG o remuxar RTSP a MP4 con `ffmpeg`.
- **Audio bidireccional**: requeriría que la cámara anunciara altavoz; este modelo no lo hace.
- **WebRTC/HLS** para reducir la latencia y evitar recodificar a JPEG.
- **Puerto dinámico** y varias cámaras en mosaico.

## 14. Reproducir el estudio

Los ejemplos leen la cámara y las credenciales de variables de entorno; no hay usuario ni
contraseña en el código del repositorio.

```powershell
$env:ONVIF_DEVICE_URL = "http://192.168.1.64/onvif/device_service"
$env:ONVIF_USER = "admin"
$env:ONVIF_PASSWORD = "tu-contraseña"
$env:ONVIF_RTSP_URL = "rtsp://192.168.1.64:554/Streaming/Channels/101"

# Inventario completo (SOAP ONVIF)
cargo run -p onvif-viewer-core --example probe_capabilities

# Pruebas de zoom y PTZ
cargo run -p onvif-viewer-core --example probe_zoom_step
cargo run -p onvif-viewer-core --example probe_ptz

# Puente de vídeo/estadísticas/audio en 127.0.0.1:8788
cargo run -p onvif-viewer-video --example probe_http
```

Con `probe_http` en marcha:

```powershell
curl.exe http://127.0.0.1:8788/stats/probe
curl.exe --max-time 5 -o frame.mjpeg http://127.0.0.1:8788/mjpeg/probe
curl.exe --max-time 3 -o audio.pcm  http://127.0.0.1:8788/audio/probe   # PCM s16le 48 kHz mono
```

La app usa las mismas rutas en `http://127.0.0.1:8787`.

---

Última revisión: diciembre de 2026. Las mediciones corresponden al firmware
`firmware-C414B-m_general-6.1.9.20260311` y pueden variar con otra versión.
