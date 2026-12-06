# Onvif Visor — Linux x86_64

Compilación nativa para **Linux x86_64** del visor ONVIF. Mismo código que la versión de
Windows: vídeo RTSP, PTZ, audio en tiempo real y pantalla completa.

Compilado con Rust 1.100.1 sobre **Debian 12 (bookworm)**, enlazado contra **glibc 2.36**,
**WebKitGTK 4.1** (2.50.6) y **GTK 3** (3.24.38).

## Contenido del paquete `.tar.gz`

| Archivo | Uso |
| --- | --- |
| `onvif-visor` | Ejecutable (ELF x86_64) |
| `onvif-visor.desktop` | Lanzador para el menú de aplicaciones |
| `icons/onvif-visor-{64,128,256}.png` | Iconos de la aplicación |
| `LEEME-linux.md` | Este archivo |

## Instalación

### Opción A: paquete `.deb` (recomendado en Debian/Ubuntu)

```sh
sudo apt install ./onvif-visor_0.1.1_amd64.deb
onvif-visor
```

El `.deb` instala el binario en `/usr/bin/onvif-visor`, el lanzador en
`/usr/share/applications/onvif-visor.desktop` y los iconos en
`/usr/share/icons/hicolor/{64,128,256}x{...}/apps/onvif-visor.png`.

### Opción B: archivo `.tar.gz`

```sh
tar -xzf onvif-visor-linux-x86_64.tar.gz
chmod +x onvif-visor
./onvif-visor
```

Para instalarlo a mano:

```sh
sudo install -Dm755 onvif-visor /usr/local/bin/onvif-visor
sudo install -Dm644 onvif-visor.desktop /usr/local/share/applications/onvif-visor.desktop
sudo install -Dm644 icons/onvif-visor-256.png /usr/local/share/icons/hicolor/256x256/apps/onvif-visor.png
```

## Requisitos

- Linux x86_64 con **glibc 2.36 o superior**: Debian 12+, Ubuntu 22.04+, Linux Mint 21+,
  Fedora 37+, etc.
- **WebKitGTK 4.1** y **GTK 3** (dependencias del WebView).
- **`libxdo`** (dependencia de Dioxus para el escritorio).
- **`ffmpeg`** en el `PATH` para vídeo RTSP real y audio. Si no está, se puede definir
  `ONVIF_FFMPEG` con la ruta completa:

  ```sh
  export ONVIF_FFMPEG=/usr/bin/ffmpeg
  ```

- Entorno gráfico X11 o Wayland. En servidores sin escritorio hay que usar XWayland/X11
  virtual (por ejemplo `xvfb-run`).

Instalación de dependencias por distribución:

```sh
# Debian 12 / Ubuntu 22.04+
sudo apt install libwebkit2gtk-4.1-0 libgtk-3-0 libxdo3 ffmpeg

# Fedora
sudo dnf install webkit2gtk4.1 gtk3 libxdo ffmpeg

# Arch Linux
sudo pacman -S webkit2gtk-4.1 gtk3 xdotool ffmpeg
```

## Uso

1. Arranca **Onvif Visor** desde el menú o con `onvif-visor` en la terminal.
2. Pulsa **Buscar en la red** (WS-Discovery) o **Añadir manualmente** con la URL del
   servicio de dispositivo, por ejemplo `http://192.168.1.64/onvif/device_service`.
3. Introduce usuario y contraseña cuando la cámara los pida.
4. Elige perfil, calidad y usa la cruceta PTZ, HOME, zoom, audio y pantalla completa.
5. La cámara activa que está mostrando vídeo se resalta con un borde verde en la lista.

Las cámaras se guardan en `~/.onvif-viewer/cameras.json` (sin contraseñas salvo que se marque
«Recordar») y el registro del puente de vídeo en `~/.onvif-viewer/video.log`.

## Verificación de integridad

El archivo `SHA256SUMS-linux.txt` de la release contiene los hashes de los paquetes. Para
comprobarlos:

```sh
sha256sum -c SHA256SUMS-linux.txt
```

## Notas

- La app abre un servidor local en `127.0.0.1:8787` para convertir RTSP a MJPEG y servir el
  audio. Si el firewall de la distribución lo bloquea, el visor no verá la imagen; permite
  conexiones locales.
- No requiere privilegios de root para ejecutarse.
- En Wayland con escalado fraccional, el WebView puede verse algo borroso; es una limitación
  conocida de WebKitGTK.
- El `.deb` declara `Conflicts`/`Replaces: onvif-viewer` para sustituir limpiamente la
  versión anterior (0.1.0) si estaba instalada.
