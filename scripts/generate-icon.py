"""Genera el icono de Onvif Visor (cámara de seguridad tipo domo).

Uso:
    pip install pillow
    python scripts/generate-icon.py

Genera en `assets/`:
    icon.png         512x512 (icono de ventana y origen)
    icon.ico         multi-tamaño para el ejecutable de Windows
    icon-64.png      64x64   (Linux hicolor)
    icon-128.png     128x128 (Linux hicolor)
    icon-256.png     256x256 (Linux hicolor)
"""

from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets"
OUT.mkdir(exist_ok=True)

S = 4  # supersampling
SIZE = 512
W = SIZE * S


def px(value: float) -> int:
    return int(round(value * S))


def box(x0: float, y0: float, x1: float, y1: float) -> tuple[int, int, int, int]:
    return (px(x0), px(y0), px(x1), px(y1))


def vertical_gradient(width: int, height: int, top: tuple, bottom: tuple) -> Image.Image:
    gradient = Image.new("RGBA", (1, height))
    for y in range(height):
        t = y / max(1, height - 1)
        color = tuple(round(a + (b - a) * t) for a, b in zip(top, bottom))
        gradient.putpixel((0, y), (*color, 255))
    return gradient.resize((width, height))


def rounded_mask(rect: tuple[int, int, int, int], radius: int) -> Image.Image:
    mask = Image.new("L", (W, W), 0)
    ImageDraw.Draw(mask).rounded_rectangle(rect, radius=radius, fill=255)
    return mask


canvas = Image.new("RGBA", (W, W), (0, 0, 0, 0))

# Fondo: cuadrado redondeado con degradado azul muy oscuro.
bg = vertical_gradient(W, W, (38, 56, 78), (11, 18, 27))
bg_mask = rounded_mask(box(8, 8, 504, 504), px(112))
canvas.paste(bg, (0, 0), bg_mask)

draw = ImageDraw.Draw(canvas, "RGBA")

# Borde sutil.
draw.rounded_rectangle(
    box(8, 8, 504, 504),
    radius=px(112),
    outline=(120, 165, 225, 55),
    width=px(1.5),
)

# Domo: semicírculo con degradado claro.
dome_rect = box(76, 60, 436, 420)
dome_mask = Image.new("L", (W, W), 0)
ImageDraw.Draw(dome_mask).pieslice(dome_rect, 0, 180, fill=255)
dome = vertical_gradient(W, W, (248, 251, 255), (163, 184, 208))
canvas.paste(dome, (0, 0), dome_mask)
draw.arc(dome_rect, 0, 180, fill=(133, 154, 180, 255), width=px(2))

# Plato de techo y cuello.
draw.rounded_rectangle(box(128, 150, 384, 198), radius=px(24), fill=(146, 168, 195, 255))
draw.rounded_rectangle(box(128, 150, 384, 169), radius=px(16), fill=(180, 198, 218, 255))
draw.rounded_rectangle(box(232, 190, 280, 246), radius=px(13), fill=(124, 146, 172, 255))
for screw_x in (158, 354):
    draw.ellipse(box(screw_x - 6, 168, screw_x + 6, 180), fill=(104, 124, 148, 255))

# Lente.
cx, cy = 256, 318
draw.ellipse(box(cx - 94, cy - 94, cx + 94, cy + 94), fill=(215, 227, 240, 255))
draw.ellipse(box(cx - 80, cy - 80, cx + 80, cy + 80), fill=(25, 37, 51, 255))
draw.ellipse(box(cx - 62, cy - 62, cx + 62, cy + 62), fill=(46, 110, 207, 255))
draw.ellipse(box(cx - 44, cy - 44, cx + 44, cy + 44), fill=(28, 73, 150, 255))
draw.ellipse(box(cx - 38, cy - 48, cx - 10, cy - 20), fill=(255, 255, 255, 165))
draw.ellipse(box(cx - 18, cy - 56, cx - 8, cy - 46), fill=(255, 255, 255, 215))

# LED verde de "en directo".
gx, gy, gr = 404, 404, 48
draw.ellipse(box(gx - gr - 10, gy - gr - 10, gx + gr + 10, gy + gr + 10), fill=(11, 18, 27, 255))
draw.ellipse(box(gx - gr, gy - gr, gx + gr, gy + gr), fill=(46, 204, 113, 255))
draw.ellipse(box(gx - gr + 14, gy - gr + 14, gx - gr + 36, gy - gr + 36), fill=(255, 255, 255, 80))

icon = canvas.resize((SIZE, SIZE), Image.LANCZOS)

icon.save(OUT / "icon.png")
icon.save(
    OUT / "icon.ico",
    sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
)
for size in (64, 128, 256):
    icon.resize((size, size), Image.LANCZOS).save(OUT / f"icon-{size}.png")

# RGBA en bruto para el icono de la ventana: se evita enlazar el decodificador
# de PNG del crate `image`, que añadiría ~1 MB al ejecutable.
(OUT / "icon-128.rgba").write_bytes(
    icon.resize((128, 128), Image.LANCZOS).convert("RGBA").tobytes()
)

print("Iconos generados en", OUT)
