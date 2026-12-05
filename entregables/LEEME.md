# Entregables — ONVIF Viewer

Compilaciones listas para ejecutar. Generadas con Rust 1.100.1 / Dioxus 0.7.10.

| Archivo | Perfil | Tamaño | Uso |
| --- | --- | --- | --- |
| `onvif-viewer-windows-x86_64-release.exe` | `release` (optimizado) | ~31.2 MB | **Recomendado** para uso normal |
| `onvif-viewer-windows-x86_64-debug.exe` | `debug` (con símbolos) | ~344 MB | Depuración; no necesario para el día a día |
| `WebView2Loader.dll` | Microsoft WebView2 SDK | 160 KB | **Imprescindible**: debe estar en la misma carpeta que el `.exe` |

## Novedades de esta versión

- **Perfiles con datos reales**: al elegir perfil se muestran códec, resolución, fps máximo,
  bitrate y audio. `PROFILE_000` es el stream principal (máxima resolución) y `PROFILE_001`
  el substream (menor resolución y bitrate, más fluido).
- **Calidad del visor**: Fluido, Equilibrado, Alta definición y Nativa. Cambian fps, ancho
  máximo y compresión JPEG del puente local; no modifican el encoder de la cámara.
- **Estadísticas en vivo**: fps, resolución, bitrate y zoom en el HUD, alimentados por
  `/stats/{id}`.
- **PTZ determinista**: cruceta `↑ ← HOME → ↓` con pasos fino/normal/amplio mediante
  `RelativeMove`. Ya no depende de un `Stop` temporizado.
- **Zoom del visor** de 1× a 4× (recorte digital central). El zoom ONVIF de la Speed B18T
  responde `Ok` pero no cambia la imagen porque no tiene zoom óptico.
- **Audio en tiempo real**: botón **🔈 Escuchar** / **🔊 Silenciar**; el G.711 de la cámara
  se convierte a PCM 48 kHz y se reproduce con Web Audio. No aparece ningún reproductor y el
  sonido se oye casi en directo (si la red se retrasa, se salta al directo).
- **Pantalla completa**: botón **⛶ Pantalla completa** y **⤡ Salir**, con los controles
  superpuestos sobre el vídeo. También **doble clic sobre la imagen** entra o sale de pantalla
  completa.
- **Guardar HOME**: mueve la cámara a la posición deseada y pulsa **Guardar HOME**; se guarda
  como preset ONVIF `HOME`. Después, **HOME** vuelve exactamente a esa posición. En esta cámara
  `SetHomePosition` responde `Ok` pero no cambia el home, por eso se usa un preset.
- **Nombres corregidos**: los scopes ONVIF llegan percent-encoded (`Speed%20B18T`). La app
  decodifica `%XX` al descubrir y migra al arrancar los nombres ya guardados, así que se ve
  `Speed B18T`.
- **Sin menú nativo**: se ha eliminado la barra File/Edit/Window de la ventana; la app usa su
  propia cabecera.
- **Más fluidez**: presets hasta 20 fps, sin espera artificial entre fotogramas y arranque de
  `ffmpeg` con `-fflags nobuffer -flags low_delay`. Medido: ~19,4 fps en Fluido (960×540) y
  ~14,3 fps en Equilibrado (1280×720).

## Ejecutar

Mantén los tres archivos juntos en la carpeta. Doble clic en el `.exe` release o:

```powershell
.\onvif-viewer-windows-x86_64-release.exe
```

### Requisitos en Windows

- Windows 10/11 x86_64.
- **Microsoft Edge WebView2 Runtime**. Viene instalado por defecto en Windows 11 y en la mayoría de Windows 10; si falta, descargarlo de
  https://developer.microsoft.com/microsoft-edge/webview2/.
- **`WebView2Loader.dll` junto al ejecutable**. Si sale el error *“no se encontró WebView2Loader.dll”*, es porque este archivo se ha movido o borrado; vuelve a copiarlo desde esta carpeta. `webview2-com` lo carga desde el directorio del proceso, no lo incrusta en el `.exe`.
- Acceso de red al segmento donde están las cámaras. Si el firewall de Windows pregunta, permitir el acceso a la red privada.
- **`ffmpeg` en el `PATH`** para vídeo RTSP real y audio (había uno instalado vía Winget en este equipo).
  Si no está, se define la variable `ONVIF_FFMPEG` con la ruta completa a `ffmpeg.exe`. Sin `ffmpeg`
  la app intenta el snapshot ONVIF, que en la Speed B18T no responde, y no hay audio.

## Comprobación de integridad (SHA-256)

```text
357D992C940F76ED1CE3D05E1F4B17906F6892EE647FC23272EA3D1D5CADAA4A  onvif-viewer-windows-x86_64-debug.exe
644C6BA5C219843CE72FB241585E5ADFF923016AB7B20585C5674C5B3CCA385B  onvif-viewer-windows-x86_64-release.exe
8427B1FC58EC707813E5C0A51EB5D69397BB333250A7B891BE4D3B123F1E0F1C  WebView2Loader.dll
```

Verificar en PowerShell:

```powershell
Get-FileHash .\onvif-viewer-windows-x86_64-release.exe -Algorithm SHA256
```

## Configuración

Las cámaras guardadas se leen/escriben en:

```text
%APPDATA%\onvif-viewer\cameras.json
```

Por defecto la contraseña se guarda como cadena vacía y solo se mantiene en memoria mientras la app está abierta. Si reinicias la app, vuelve a introducirla para las cámaras que requieran autenticación.

Si marcas **Guardar credenciales en este dispositivo** (al añadir) o **Recordar usuario y contraseña** (al editar), el campo `remember` pasa a `true` y la contraseña se escribe en texto plano en ese JSON. Usa esa opción solo en equipos de confianza.

### Cambiar cámaras desde la interfaz

Cada fila de la lista tiene **✎** para editar nombre, URL, usuario y contraseña, y **✕** para eliminar la cámara. Si pulsas una cámara y aparece `Sender not Authorized`, la app abre sola el formulario de credenciales: introdúcelas y pulsa **Guardar y conectar**.

La ventana se llama **ONVIF Viewer por dmlan**, igual que el título de la aplicación. Si el visor muestra el fondo negro sin imagen, debajo de la URI RTSP aparece `Error de imagen: …` con el motivo exacto del fallo del stream (además de `%APPDATA%\onvif-viewer\video.log`). El stream reintenta automáticamente, así que no hace falta reconectar. Durante la reproducción, el HUD muestra fps, resolución y bitrate reales; si se queda en «fps: midiendo…», comprueba que `ffmpeg` esté disponible.

## Plataformas no incluidas en esta entrega

En este entorno solo está instalado el target `x86_64-pc-windows-gnu`. No había Android NDK ni toolchain de enlazado para Linux, por lo que **no se generaron** el APK de Android ni el binario de Linux. Para producirlos:

- Linux: compilar en una distro Linux con `webkit2gtk-4.1-dev` (`cargo build -p onvif-viewer --release`).
- Android: instalar Android Studio + NDK + targets Rust y usar `dx bundle -p onvif-viewer --platform android --release` (ver `../README.md`).

## Nota sobre el enlazado

Estos ejecutables se generaron con el workaround de `libgcc`/`libgcc_eh` descrito en `../README.md` porque el MinGW del entorno no incluía esas bibliotecas. El resultado es un binario Windows normal; el parche solo afectó al proceso de compilación.
