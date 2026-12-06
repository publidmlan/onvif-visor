# Onvif Visor

Visor de cámaras IP **ONVIF** escrito en Rust con [Dioxus](https://dioxuslabs.com/).
Un único código base para **Windows, Linux y Android**.

Funciones actuales:

1. **Descubrimiento** de cámaras en la red mediante WS-Discovery y alta manual por URL.
2. **Vídeo real** por RTSP convertido a MJPEG local (con respaldo de snapshot ONVIF).
3. **Perfiles** `PROFILE_000` (principal) y `PROFILE_001` (substream), con sus datos reales.
4. **Calidad** seleccionable (fluido, equilibrado, alta definición, nativa) y **zoom digital** del visor.
5. **PTZ determinista** con cruceta y pasos finos/normal/amplio, más `HOME`.
6. **Estadísticas** en vivo: fps, resolución, bitrate, tamaño de fotograma y errores.
7. **Audio en tiempo real** sin reproductor visible (G.711 → PCM 48 kHz con Web Audio) y
   **pantalla completa** con controles superpuestos.
8. **Lista de cámaras editable**; la contraseña no se guarda salvo que se marque «Recordar».
9. **Identidad propia**: nombre **Onvif Visor**, icono de cámara de seguridad y **borde verde**
   en la cámara activa mientras está mostrando vídeo.

> Estudio técnico completo del dispositivo de referencia (Meari Speed B18T): [`docs/ESTUDIO-CAMARA.md`](docs/ESTUDIO-CAMARA.md).

## Descargas

Los binarios se publican como *assets* de GitHub, no dentro del repositorio:

| Sistema | Archivo | Notas |
| --- | --- | --- |
| Windows x86_64 | `onvif-visor-windows-x86_64.exe` | Necesita `WebView2Loader.dll` en la misma carpeta |
| Linux x86_64 (Debian/Ubuntu) | `onvif-visor_0.1.1_amd64.deb` | `sudo apt install ./onvif-visor_0.1.1_amd64.deb` |
| Linux x86_64 (genérico) | `onvif-visor-linux-x86_64.tar.gz` | Incluye `LEEME-linux.md`, lanzador `.desktop` e iconos |

Descarga e instrucciones: <https://github.com/publidmlan/onvif-visor/releases/latest>.
La versión Linux requiere **glibc 2.36+**, **WebKitGTK 4.1**, **GTK 3** y **`ffmpeg`**.

## Estructura del workspace

```text
onvif-viewer/
├── Cargo.toml              # workspace y dependencias compartidas
├── Dioxus.toml             # configuración de la CLI (incluye permisos Android)
├── crates/
│   ├── core/               # ONVIF: descubrimiento, sesión, perfiles, snapshot, PTZ, persistencia
│   ├── video/              # servidor Axum local: RTSP→MJPEG, estadísticas y audio
│   └── ui/                 # aplicación Dioxus (features `desktop` / `mobile`)
├── docs/                   # estudio de la cámara y notas técnicas
├── entregables/            # artefactos locales de release (los binarios van a GitHub)
└── scripts/                # empaquetado y utilidades
```

| Crate | Paquete | Responsabilidad |
| --- | --- | --- |
| `crates/core` | `onvif-viewer-core` | Envoltorio sobre [`oxvif`](https://crates.io/crates/oxvif): perfiles enriquecidos, `GetStreamUri`, `GetSnapshotUri`, PTZ relativo y HOME mediante preset ONVIF, descubrimiento y persistencia JSON **sin contraseñas**. |
| `crates/video` | `onvif-viewer-video` | HTTP local en `127.0.0.1:8787`: `/mjpeg/{id}`, `/snapshot/{id}`, `/status/{id}`, `/stats/{id}` y `/audio/{id}`. |
| `crates/ui` | `onvif-viewer` | Estado global, runtime tokio, lista de cámaras, perfiles, calidad, cruceta PTZ, HUD, audio y pantalla completa. |

## Requisitos

- Rust **1.88 o superior** (verificado con 1.100.1).
- En Windows: un linker C funcionando (`link.exe` de MSVC **o** MinGW-w64 con `gcc`).
- En Linux: `webkit2gtk-4.1` (o `webkit2gtk-4.0` según distro) para el WebView de Dioxus.
- Para Android: Android Studio con SDK, NDK y CMAKE, además de los targets Rust para Android.

## Desktop (Windows / Linux)

```sh
# Comprobación rápida
cargo check --workspace --all-targets

# Ejecutar
cargo run -p onvif-viewer

# O con la CLI de Dioxus (recarga en caliente)
dx serve -p onvif-viewer --platform desktop
```

En Linux, antes de compilar puede hacer falta instalar las dependencias del WebView, p. ej. en Debian/Ubuntu:

```sh
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev \
    libssl-dev libayatana-appindicator3-dev librsvg2-dev ffmpeg
```

Para generar los paquetes Linux (con el binario ya compilado):

```sh
cargo build -p onvif-viewer --release
bash scripts/package-linux.sh target/release/onvif-viewer 0.1.1 entregables
```

Genera `onvif-visor-linux-x86_64.tar.gz`, `onvif-visor_0.1.1_amd64.deb` y
`SHA256SUMS-linux.txt`. El binario resultante requiere glibc 2.36 o superior (Debian 12+,
Ubuntu 22.04+) y WebKitGTK 4.1; `ffmpeg` debe estar en el `PATH` o en `ONVIF_FFMPEG`.

### Uso básico

1. Pulse **Buscar en la red**. El descubrimiento WS-Discovery envía un probe UDP y muestra las cámaras que responden.
2. Si no aparece, use **Añadir manualmente** con la URL del servicio de dispositivo, p. ej.
   `http://192.168.1.64/onvif/device_service`, más usuario y contraseña.
3. Pulse sobre una cámara para conectar: se cargan los perfiles, la URI de snapshot y la URI de stream RTSP.
   - Las cámaras descubiertas no tienen credenciales. Si el dispositivo responde
     `Sender not Authorized`, la app abre automáticamente el formulario **Credenciales requeridas**;
     introduce usuario/contraseña y pulsa **Guardar y conectar**.
4. Elija un perfil en el desplegable. La app muestra resolución, fps máximo, bitrate y audio de
   cada perfil:
   - **`PROFILE_000`** es el stream principal (en la Speed B18T, 2304×1296 a 1280 kbps): máxima calidad.
   - **`PROFILE_001`** es el substream (640×360 a 512 kbps): más fluido y con menos red.
5. Elija una **calidad** de visor: «Fluido» (20 fps, 960 px), «Equilibrado» (15 fps, 1280 px),
   «Alta definición» (10 fps, 1920 px) o «Nativa» (6 fps, sin reescalar). La calidad actúa sobre
   el puente local, no sobre el encoder de la cámara.
6. La **cruceta PTZ** envía un desplazamiento fijo (`RelativeMove`) por clic, con paso fino,
   normal o amplio. **Guardar HOME** guarda la posición actual como preset ONVIF `HOME` y
   `HOME` vuelve a él; si aún no existe ese preset, `HOME` usa el home de fábrica. En esta
   cámara `SetHomePosition` responde `Ok` pero no cambia el home, por eso se usa un preset.
7. **Zoom visor** (`−` / `+`, 1×–4×) recorta digitalmente el centro de la imagen. El zoom ONVIF
   de esta cámara responde pero no mueve ninguna lente; por eso se ofrece el zoom digital.
8. **🔈 Escuchar** activa el audio G.711 de la cámara convertido a PCM 48 kHz y reproducido
   con Web Audio, sin reproductor visible y con el sonido casi en directo. **🔊 Silenciar** lo
   corta inmediatamente.
9. **⛶ Pantalla completa** ocupa la ventana y deja la cruceta, la calidad y el audio como
   controles superpuestos; **⤡ Salir** vuelve a la ventana normal. También puede hacer
   **doble clic sobre la imagen** para entrar o salir de pantalla completa.

La ventana de escritorio y el encabezado de la aplicación se llaman **Onvif Visor por dmlan**.
El icono (cámara de seguridad tipo domo) se genera con `python scripts/generate-icon.py` y se
incrusta tanto en la ventana como en el `.exe` de Windows. En la lista de cámaras, la cámara
activa que está entregando fotogramas se resalta con un **borde verde**.
La ventana no muestra la barra de menú nativa (File/Edit/Window): la app usa su propia cabecera.
Los nombres de cámara anunciados por WS-Discovery llegan percent-encoded (`Speed%20B18T`); la
app los decodifica y muestra `Speed B18T`, incluidos los ya guardados en `cameras.json`.

### Diagnosticar el visor en blanco

El puente MJPEG reintenta cada 250 ms y nunca cierra el stream: si la cámara deja de enviar JPEG,
la imagen vuelve sola en cuanto el dispositivo responde. Cuando hay un fallo, la UI muestra
`Error de imagen: …` junto a las URI. También se pueden consultar:

```powershell
curl.exe http://127.0.0.1:8787/status/<id-de-la-camara>
curl.exe http://127.0.0.1:8787/stats/<id-de-la-camara>   # fps, resolución, bitrate, zoom, error
curl.exe http://127.0.0.1:8787/snapshot/<id-de-la-camara>
curl.exe --max-time 3 -o audio.pcm http://127.0.0.1:8787/audio/<id-de-la-camara>   # PCM s16le 48 kHz mono
```

`/stats` se actualiza mientras el WebView consume el stream; si nadie mira la cámara, el
contador de fotogramas se queda quieto. El HUD de la app consulta ese JSON cada segundo.
Los errores también se registran en `%APPDATA%\onvif-viewer\video.log` (en Linux/Android,
`$HOME/.onvif-viewer/video.log`).

### Editar y eliminar cámaras

Cada fila de la lista tiene dos botones: **✎** (editar) y **✕** (eliminar).
El editor permite cambiar nombre, URL, usuario y contraseña sin volver a añadir la cámara.
Si se elimina la cámara activa, también se cierra su sesión y su stream.

### ¿Dónde se guardan?

| Sistema | Archivo |
| --- | --- |
| Windows | `%APPDATA%\onvif-viewer\cameras.json` |
| Linux / Android | `$HOME/.onvif-viewer/cameras.json` |

El archivo es JSON legible. Ejemplo:

```json
[
  {
    "id": "0b3f…",
    "name": "Portal",
    "device_url": "http://192.168.1.64/onvif/device_service",
    "username": "admin",
    "password": "",
    "remember": false
  }
]
```

- Por defecto `password` se escribe **vacío** y el valor real solo se conserva en memoria.
- Si marcas **Guardar credenciales en este dispositivo** (o **Recordar usuario y contraseña** en el editor),
  el campo `remember` pasa a `true` y la contraseña se guarda en **texto plano** en ese JSON.
  Solo activa esta opción si el dispositivo es de tu confianza.

## Android

La feature `mobile` activa `dioxus/mobile`. El `Dioxus.toml` de la raíz declara el paquete
`com.onvifviewer.app` y los permisos `INTERNET` y `ACCESS_NETWORK_STATE`, necesarios tanto para
WS-Discovery (UDP multicast) como para el servidor local de vídeo.

```powershell
# 1. Targets Rust
rustup target add aarch64-linux-android armv7-linux-androideabi

# 2. Variables de entorno (Windows, ajustar versiones/rutas a tu instalación)
[System.Environment]::SetEnvironmentVariable("JAVA_HOME", "C:\Program Files\Android\Android Studio\jbr", "User")
[System.Environment]::SetEnvironmentVariable("ANDROID_HOME", "$env:LocalAppData\Android\Sdk", "User")
[System.Environment]::SetEnvironmentVariable("NDK_HOME", "$env:LocalAppData\Android\Sdk\ndk\25.2.9519653", "User")
```

En Linux/macOS exporte `JAVA_HOME`, `ANDROID_HOME` y `NDK_HOME` de forma equivalente.

```sh
# Desarrollo con emulador o dispositivo conectado
dx serve -p onvif-viewer --platform android

# Compilación directa de la biblioteca (sin empaquetar APK)
cargo build -p onvif-viewer --target aarch64-linux-android --no-default-features --features mobile

# APK firmado para release
dx bundle -p onvif-viewer --platform android --release
```

> `dx serve`/`dx bundle` generan el `AndroidManifest.xml` a partir de `Dioxus.toml`.
> Si compila solo con `cargo build`, deberá crear el proyecto Android (por ejemplo con
> `cargo mobile init`) para obtener el manifest y el wrapper de la actividad.

### Red en Android

- WS-Discovery usa multicast UDP (`239.255.255.250:3702`). Algunas redes Wi-Fi y emuladores
  bloquean el multicast; en ese caso use el añadido manual por IP.
- El servidor MJPEG escucha en `127.0.0.1:8787` **dentro del proceso de la app**. El WebView
  accede a él mediante `http://127.0.0.1:8787/mjpeg/{id}`, por lo que no se expone a la red.
  Lo mismo vale para `/stats/{id}` y `/audio/{id}`.
- En dispositivos reales, el firewall del router no afecta al visor local, pero sí la
  conectividad con la cámara (mismo segmento de red o rutas adecuadas).

## ¿Cómo se muestra el vídeo?

Los WebView de Windows, Linux y Android no reproducen RTSP de forma nativa. `crates/video`
convierte el stream en `multipart/x-mixed-replace` y el navegador solo ve un `<img>`:

1. **Fuente principal: RTSP + `ffmpeg`.** Se usa la URI de `GetStreamUri` con las credenciales
   de la cámara; `ffmpeg` decodifica el H.264 y lo recodifica a JPEG con baja latencia
   (`-fflags nobuffer -flags low_delay`). El filtro combina:
   - `fps` según la calidad elegida (20 / 15 / 10 / 6),
   - recorte central `crop=trunc(iw/zoom/2)*2:trunc(ih/zoom/2)*2` si el zoom digital es mayor que 1×
     (dimensiones pares para que el JPEG no falle),
   - `scale='min(ancho,iw)':-2` para limitar el ancho,
   - `-q:v` (10 / 8 / 6 / 5) para la compresión JPEG.
   Es necesario tener `ffmpeg` en el `PATH` (o definir `ONVIF_FFMPEG` con su ruta).
2. **Respaldo: `GetSnapshotUri`.** Si no hay RTSP registrado, se descarga el JPEG por HTTP
   con autenticación Digest/Basic.
3. **Estadísticas.** Cada fotograma entregado se mide en el servidor: fps real de los últimos
   segundos, dimensiones del JPEG, bytes, bitrate y último error. El WebView los pide a
   `/stats/{id}` con `fetch` y los muestra en el HUD.
4. **Audio.** `ffmpeg` abre el mismo RTSP en paralelo, descarta el vídeo y entrega el G.711
   como PCM s16le a 48 kHz en `/audio/{id}`. El WebView usa la Web Audio API para programar
   los buffers directamente, sin elemento `<audio>`; si la cola supera ~350 ms se descarta y
   se salta al directo para mantener la conversación en tiempo real.

Esta cámara (Speed B18T) anuncia `http://192.168.1.106:8000/snapshot`, pero su servidor solo
acepta SOAP en `:8000` y cierra cualquier GET: por eso el visor basado solo en snapshot quedaba
en blanco. Con el puente RTSP funciona con vídeo real.

### Rendimiento y calidad

El visor no cambia el encoder de la cámara (eso lo hace el selector de **perfil**). La
**calidad** ajusta el coste local: menos fps y menos resolución reducen CPU y latencia.
Combinaciones recomendadas:

| Objetivo | Perfil | Calidad |
| --- | --- | --- |
| Máxima fluidez | `PROFILE_001` (640×360) | Fluido |
| Uso normal | `PROFILE_001` o `PROFILE_000` | Equilibrado |
| Máximo detalle | `PROFILE_000` (2304×1296) | Alta definición / Nativa |

El **zoom del visor** recorta el centro del fotograma antes de escalar. No sustituye a un zoom
óptico: la imagen pierde campo de visión y no gana detalle real.

### ¿Cómo aumentar los fps?

La cámara entrega como máximo 20 fps (su encoder está configurado a 20). El visor pide esos
20 fps en «Fluido» y añade `-fflags nobuffer -flags low_delay` a `ffmpeg` para no acumular
retraso. Medido con la Speed B18T:

| Combinación | Resultado real |
| --- | --- |
| `PROFILE_001` + Fluido | ~19,4 fps a 960×540, ~2,5 Mbps |
| `PROFILE_000` + Equilibrado | ~14,3 fps a 1280×720, ~3,0 Mbps |

Si todavía se ve poco fluido:

1. Use **`PROFILE_001`** (substream 640×360) en lugar del principal.
2. Elija **«Fluido»**: es el preset con más fps y menos resolución.
3. Evite el zoom digital alto: recorta y obliga a reescalar más píxeles.
4. Use red cableada o Wi-Fi 5/6 estable; el RTSP va por TCP.
5. Cierre otras instancias del visor: cada una lanza su propio `ffmpeg`.
6. Para 20 fps reales sin recodificar a JPEG haría falta WebRTC o HLS, que está en los
   próximos pasos. El límite duro sigue siendo los 20 fps del encoder de la cámara.

## Limitaciones conocidas

- El visor es MJPEG (fps configurable, 6–20), no RTSP/H.264 nativo en el WebView.
- Hace falta `ffmpeg` instalado para el vídeo y el audio; sin él se usa el respaldo de snapshot
  (y no hay audio ni estadísticas de stream).
- Esta cámara **no tiene zoom óptico**: el zoom ONVIF responde `Ok` pero no altera la imagen.
  El visor ofrece zoom digital (1×–4×) por recorte central.
- El firmware acepta `SetHomePosition` pero **no lo aplica**: **Guardar HOME** guarda un preset
  ONVIF `HOME` en su lugar.
- La cámara **no implementa `GetStatus` de PTZ**: no hay posición ni estado de movimiento.
- PTZ por pasos fijos (`RelativeMove`): no hay seguimiento continuo al mantener pulsado.
- El puerto local `8787` es fijo: una segunda instancia no podrá enlazarlo y el visor quedará en blanco.
- Solo se mantiene una sesión ONVIF activa a la vez (al cambiar de cámara se sustituye).
- Si no marcas «Recordar», tendrás que volver a introducir la contraseña cada vez que reinicies la app.
- Tests unitarios limitados (decodificación de nombres). La verificación real se hizo con
  `cargo check`, `cargo test` y pruebas con la cámara del salón; los ejemplos temporales de
  HOME ya se retiraron.

## Próximos pasos sugeridos

- [ ] Integrar WebRTC/HLS para evitar el proceso `ffmpeg` externo y reducir latencia.
- [ ] Botones de acceso rápido a presets PTZ adicionales (el preset `HOME` ya está implementado).
- [ ] Controles de imagen (`SetImagingSettings`): brillo, contraste, WDR, IR.
- [ ] Detección de movimiento usando el tema `CellMotionDetector/Motion`.
- [ ] Grabación local (MJPEG o remux RTSP → MP4) y captura de instantáneas.
- [ ] Puerto del servidor de vídeo dinámico (`0`) y descubrimiento del puerto desde la UI.
- [ ] Tests unitarios del parser de descubrimiento y de la persistencia.
- [ ] Perfilado en Android y soporte para varias cámaras simultáneas en mosaico.

## Solución de problemas

### Windows: `gcc: error: libgcc_eh.a: No such file or directory`

Algunas instalaciones de llvm-mingw no incluyen `libgcc.a`/`libgcc_eh.a`. Un workaround
temporal es crear esas bibliotecas a partir de las que sí trae el toolchain y pasar la ruta
mediante `RUSTFLAGS`:

```powershell
$dir = "$env:LOCALAPPDATA\Temp\opencode\mingw-fake-lib"
New-Item -ItemType Directory -Force $dir | Out-Null
Copy-Item "<llvm-mingw>\lib\clang\<ver>\lib\windows\x86_64\libclang_rt.builtins-x86_64.a" "$dir\libgcc.a"
Copy-Item "<llvm-mingw>\x86_64-w64-mingw32\lib\libunwind.a" "$dir\libgcc_eh.a"
$env:RUSTFLAGS = "-L native=$dir"
cargo build -p onvif-viewer
```

Esto es exclusivamente un parche del entorno de desarrollo; en una instalación normal de
Rust con MSVC o MinGW completo no hace falta.

### Windows: “No se encontró WebView2Loader.dll”

`webview2-com` carga `WebView2Loader.dll` desde el directorio del ejecutable; no lo incrusta
en el `.exe`. Copia el DLL generado por `webview2-com-sys` junto al binario:

```powershell
$dll = Get-ChildItem target\release\build\webview2-com-sys -Filter WebView2Loader.dll -Recurse |
    Where-Object { $_.FullName -match '\\x64\\' } | Select-Object -First 1
Copy-Item $dll.FullName .\entregables\WebView2Loader.dll
```

Para automatizar la compilación + copia + hashes:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\prepare-windows-bundle.ps1
```

El bundle resultante queda en `entregables/` (ver `entregables/LEEME.md`).

### Linux: la ventana no abre

- Comprueba que hay sesión gráfica: `echo $DISPLAY` (X11) o `echo $WAYLAND_DISPLAY` (Wayland).
  En un servidor sin escritorio se puede usar `xvfb-run ./onvif-viewer`, aunque no habrá vídeo
  visible.
- Verifica las dependencias: `ldd ./onvif-viewer | grep 'not found'` no debe devolver nada.
  Si falta WebKitGTK 4.1, instala `libwebkit2gtk-4.1-0` (Debian/Ubuntu).
- Si el binario se descargó como asset, dale permisos de ejecución: `chmod +x onvif-viewer`.

### Linux: se conecta pero la imagen queda en blanco

- Confirma que `ffmpeg -version` funciona. Sin `ffmpeg` solo queda el respaldo de snapshot, que
  muchas cámaras no sirven por HTTP.
- Revisa el puerto local: `curl http://127.0.0.1:8787/status/<id>` y
  `curl http://127.0.0.1:8787/stats/<id>`.
- El registro está en `~/.onvif-viewer/video.log`.
