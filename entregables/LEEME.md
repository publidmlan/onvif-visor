# Entregables — Onvif Visor

Compilaciones listas para ejecutar. Generadas con Rust 1.100.1 / Dioxus 0.7.10.

| Archivo | Perfil | Tamaño | Uso |
| --- | --- | --- | --- |
| `onvif-visor-windows-x86_64.exe` | `release` (tamaño optimizado) | 5,59 MB | **Recomendado** para uso normal |
| `WebView2Loader.dll` | Microsoft WebView2 SDK | 160 KB | **Imprescindible**: debe estar en la misma carpeta que el `.exe` |

## Novedades de la versión 0.1.1

- **Nuevo nombre e icono**: la app pasa a llamarse **Onvif Visor** y usa un icono de cámara de
  seguridad tipo domo, tanto en la ventana como en el ejecutable de Windows.
- **Borde verde en la cámara activa**: en la lista de la izquierda, la cámara conectada que está
  mostrando vídeo se resalta con un borde verde (solo cuando llegan fotogramas y no hay error).
- **Ejecutable mucho más pequeño**: el perfil `release` ahora usa `opt-level="s"`, LTO `fat`,
  `codegen-units=1`, `panic=abort` y `strip="symbols"`. El `.exe` baja de **~31 MB a ~5,6 MB**
  sin perder funciones.

Funciones incluidas (sin cambios respecto a 0.1.0):

- Perfiles `PROFILE_000` (principal) y `PROFILE_001` (substream) con códec, resolución, fps,
  bitrate y audio reales.
- Calidad del visor (Fluido, Equilibrado, Alta definición, Nativa) y zoom digital de 1× a 4×.
- PTZ determinista con cruceta, pasos fino/normal/amplio y **HOME** guardable como preset ONVIF.
- Estadísticas en vivo en el HUD: fps, resolución, bitrate, zoom y errores.
- Audio G.711 → PCM 48 kHz en tiempo real y pantalla completa con controles superpuestos.

## Ejecutar

Mantén el `.exe` y `WebView2Loader.dll` juntos en la misma carpeta. Doble clic en el `.exe` o:

```powershell
.\onvif-visor-windows-x86_64.exe
```

### Requisitos en Windows

- Windows 10/11 x86_64.
- **Microsoft Edge WebView2 Runtime**. Viene instalado por defecto en Windows 11 y en la mayoría
  de Windows 10; si falta, descárgalo de
  https://developer.microsoft.com/microsoft-edge/webview2/.
- **`WebView2Loader.dll` junto al ejecutable**. Si sale el error *“no se encontró
  WebView2Loader.dll”*, vuelve a copiarlo desde la release.
- Acceso de red al segmento donde están las cámaras. Si el firewall de Windows pregunta, permite
  el acceso a la red privada.
- **`ffmpeg` en el `PATH`** para vídeo RTSP real y audio. Si no está, define `ONVIF_FFMPEG` con
  la ruta completa a `ffmpeg.exe`. Sin `ffmpeg` la app intenta el snapshot ONVIF y no hay audio.

## Comprobación de integridad (SHA-256)

```text
0A55F277B77A0F3F779C7CCF734B5FAF0B16120E9711E97FC93FC4ACBD7A2038  onvif-visor-windows-x86_64.exe
8427B1FC58EC707813E5C0A51EB5D69397BB333250A7B891BE4D3B123F1E0F1C  WebView2Loader.dll
```

Verificar en PowerShell:

```powershell
Get-FileHash .\onvif-visor-windows-x86_64.exe -Algorithm SHA256
```

## Configuración

Las cámaras guardadas se leen/escriben en:

```text
%APPDATA%\onvif-viewer\cameras.json
```

Por defecto la contraseña se guarda como cadena vacía y solo se mantiene en memoria mientras la
app está abierta. Si marcas **Guardar credenciales en este dispositivo** (al añadir) o
**Recordar usuario y contraseña** (al editar), la contraseña se escribe en texto plano en ese
JSON. Usa esa opción solo en equipos de confianza.

### Cambiar cámaras desde la interfaz

Cada fila de la lista tiene **✎** para editar nombre, URL, usuario y contraseña, y **✕** para
eliminar la cámara. Si al conectar aparece `Sender not Authorized`, la app abre sola el formulario
de credenciales: introdúcelas y pulsa **Guardar y conectar**.

La ventana se llama **Onvif Visor por dmlan**, igual que el encabezado de la aplicación. Si el
visor muestra el fondo negro sin imagen, debajo de la URI RTSP aparece `Error de imagen: …` con el
motivo exacto del fallo (además de `%APPDATA%\onvif-viewer\video.log`). El stream reintenta
automáticamente.

## Nota sobre el enlazado

Estos ejecutables se generaron con el workaround de `libgcc`/`libgcc_eh` descrito en `../README.md`
porque el MinGW del entorno no incluía esas bibliotecas. El resultado es un binario Windows normal;
el parche solo afectó al proceso de compilación.
