"""Gera a identidade visual do GodSpeak Windows: ícone do app e ícones da bandeja.

Tudo é desenhado aqui (um microfone, como no app do Android), em vez de ficar
guardado como imagens soltas. Para refazer os arquivos:

    python scripts/generate_icons.py

Precisa só do Pillow (`pip install pillow`).
"""

from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parent.parent / "src-tauri"
ICONS = ROOT / "icons"
RES = ROOT / "resources"

BLUE_TOP = (88, 176, 242)
BLUE_BOTTOM = (47, 127, 196)
BLUE = (74, 163, 232)
RED = (229, 72, 77)
AMBER = (245, 166, 35)
WHITE = (255, 255, 255)
BLACK = (0, 0, 0)

SS = 8  # supersampling: desenha 8x maior e reduz, para bordas suaves


def mic_mask(size, scale=1.0, dx=0.0, dy=0.0):
    """Máscara (L) do microfone, num quadro de 100x100 ampliado para `size`."""
    big = size * SS
    k = big / 100.0

    m = Image.new("L", (big, big), 0)
    d = ImageDraw.Draw(m)

    def X(x):
        return ((x - 50) * scale + 50 + dx) * k

    def Y(y):
        return ((y - 51) * scale + 51 + dy) * k

    def S(v):
        return v * scale * k

    # corpo (cápsula)
    d.rounded_rectangle([X(37), Y(12), X(63), Y(58)], radius=S(13), fill=255)
    # arco de baixo (aro em "U")
    cx, cy, ro, ri = 50, 46, 27, 20
    d.pieslice([X(cx - ro), Y(cy - ro), X(cx + ro), Y(cy + ro)], 0, 180, fill=255)
    hole = Image.new("L", (big, big), 0)
    hd = ImageDraw.Draw(hole)
    hd.ellipse([X(cx - ri), Y(cy - ri), X(cx + ri), Y(cy + ri)], fill=255)
    m = ImageChops.subtract(m, hole)
    # a metade de cima do aro não existe: apaga acima do centro do arco
    cut = Image.new("L", (big, big), 0)
    ImageDraw.Draw(cut).rectangle([0, 0, big, Y(cy)], fill=255)
    # mas o corpo (cápsula) tem que continuar: redesenha
    body = Image.new("L", (big, big), 0)
    ImageDraw.Draw(body).rounded_rectangle(
        [X(37), Y(12), X(63), Y(58)], radius=S(13), fill=255
    )
    m = ImageChops.lighter(ImageChops.subtract(m, cut), body)
    d = ImageDraw.Draw(m)
    # pontas arredondadas do aro
    r = (ro - ri) / 2
    for ex in (cx - (ro + ri) / 2, cx + (ro + ri) / 2):
        d.ellipse([X(ex - r), Y(cy - r), X(ex + r), Y(cy + r)], fill=255)
    # haste e base
    d.rectangle([X(46.5), Y(70), X(53.5), Y(82)], fill=255)
    d.rounded_rectangle([X(35), Y(80), X(65), Y(87)], radius=S(3.5), fill=255)
    return m


def circle_mask(size, radius=0.5, cx=0.5, cy=0.5):
    big = size * SS
    m = Image.new("L", (big, big), 0)
    ImageDraw.Draw(m).ellipse(
        [(cx - radius) * big, (cy - radius) * big, (cx + radius) * big, (cy + radius) * big],
        fill=255,
    )
    return m


def bars_mask(size):
    """Cinco barras de som (estado "transcrevendo")."""
    big = size * SS
    k = big / 100.0
    m = Image.new("L", (big, big), 0)
    d = ImageDraw.Draw(m)
    heights = [22, 40, 56, 40, 22]
    w, gap = 9, 5
    total = 5 * w + 4 * gap
    x = 50 - total / 2
    for h in heights:
        d.rounded_rectangle(
            [x * k, (50 - h / 2) * k, (x + w) * k, (50 + h / 2) * k], radius=w / 2 * k, fill=255
        )
        x += w + gap
    return m


def bang_mask(size, cx, cy, h):
    """Um "!" centrado em (cx, cy), com altura h (frações do quadro)."""
    big = size * SS
    m = Image.new("L", (big, big), 0)
    d = ImageDraw.Draw(m)
    w = h * 0.18
    top, bottom = cy - h / 2, cy + h / 2
    d.rounded_rectangle(
        [(cx - w) * big, top * big, (cx + w) * big, (top + h * 0.62) * big],
        radius=w * big,
        fill=255,
    )
    d.ellipse(
        [(cx - w) * big, (bottom - 2 * w) * big, (cx + w) * big, bottom * big], fill=255
    )
    return m


def solid(size, color, mask):
    out = Image.new("RGBA", mask.size, color + (0,))
    out.putalpha(mask)
    return out.resize((size, size), Image.LANCZOS)


def vgradient(size, top, bottom):
    img = Image.new("RGB", (size, size))
    px = img.load()
    for y in range(size):
        t = y / max(size - 1, 1)
        c = tuple(round(top[i] + (bottom[i] - top[i]) * t) for i in range(3))
        for x in range(size):
            px[x, y] = c
    return img


# ---------- ícone do app ----------

def app_icon(size, shape="squircle"):
    big = size * SS
    bg = vgradient(big, BLUE_TOP, BLUE_BOTTOM).convert("RGBA")
    if shape == "squircle":
        mask = Image.new("L", (big, big), 0)
        ImageDraw.Draw(mask).rounded_rectangle([0, 0, big - 1, big - 1], radius=int(big * 0.225), fill=255)
    elif shape == "round":
        mask = circle_mask(size)
    else:  # "full": quadrado inteiro (Android escolhe a forma)
        mask = Image.new("L", (big, big), 255)
    bg.putalpha(mask)
    mic = Image.new("RGBA", (big, big), WHITE + (0,))
    mic.putalpha(mic_mask(size, scale=0.78))
    # sombra suave sob o microfone, para destacar
    shadow = Image.new("RGBA", (big, big), (10, 40, 80, 0))
    shadow.putalpha(mic_mask(size, scale=0.78, dy=1.6).point(lambda v: int(v * 0.28)))
    out = Image.alpha_composite(Image.alpha_composite(bg, shadow), mic)
    return out.resize((size, size), Image.LANCZOS)


def app_foreground(size):
    """Só o microfone, na área segura (para ícone adaptável do Android)."""
    big = size * SS
    mic = Image.new("RGBA", (big, big), WHITE + (0,))
    mic.putalpha(mic_mask(size, scale=0.5))
    return mic.resize((size, size), Image.LANCZOS)


# ---------- ícones da bandeja ----------

def tray_idle(color):
    return solid(64, color, mic_mask(64, scale=1.0))


def knock_out(size, color, base, hole):
    """`base` preenchido com `color`, com `hole` vazado (transparente)."""
    alpha = ImageChops.subtract(base, hole)
    return solid(size, color, alpha)


def tray_recording(color):
    return knock_out(64, color, circle_mask(64), mic_mask(64, scale=0.62))


def tray_transcribing(color):
    return knock_out(64, color, circle_mask(64), bars_mask(64))


def tray_warning(color):
    size = 64
    mic = mic_mask(size, scale=0.9, dx=-9, dy=-7)
    badge = circle_mask(size, radius=0.25, cx=0.75, cy=0.75)
    ring = circle_mask(size, radius=0.285, cx=0.75, cy=0.75)
    # afasta o microfone do emblema para ficarem separados
    mic = ImageChops.subtract(mic, ring)
    alpha = ImageChops.lighter(mic, ImageChops.subtract(badge, bang_mask(size, 0.75, 0.75, 0.28)))
    return solid(size, color, alpha)


def colored_idle():
    return solid(64, BLUE, mic_mask(64))


def colored_circle(circle_color, glyph_mask):
    base = solid(64, circle_color, circle_mask(64))
    glyph = solid(64, WHITE, glyph_mask)
    return Image.alpha_composite(base, glyph)


def colored_warning():
    size = 64
    mic = solid(size, BLUE, ImageChops.subtract(
        mic_mask(size, scale=0.9, dx=-9, dy=-7), circle_mask(size, radius=0.285, cx=0.75, cy=0.75)))
    badge = solid(size, AMBER, circle_mask(size, radius=0.25, cx=0.75, cy=0.75))
    bang = solid(size, WHITE, bang_mask(size, 0.75, 0.75, 0.28))
    return Image.alpha_composite(Image.alpha_composite(mic, badge), bang)


def save(img, path):
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path)
    print("escrito", path.relative_to(ROOT))


def main():
    # bandeja: claro (ícone branco, para barra escura) e escuro (ícone preto)
    for suffix, color in (("", WHITE), ("_dark", BLACK)):
        save(tray_idle(color), RES / f"tray_idle{suffix}.png")
        save(tray_recording(color), RES / f"tray_recording{suffix}.png")
        save(tray_transcribing(color), RES / f"tray_transcribing{suffix}.png")
        save(tray_warning(color), RES / f"tray_idle_warning{suffix}.png")
    # bandeja colorida
    save(colored_idle(), RES / "handy.png")
    save(colored_circle(RED, mic_mask(64, scale=0.62)), RES / "recording.png")
    save(colored_circle(BLUE, bars_mask(64)), RES / "transcribing.png")
    save(colored_warning(), RES / "handy_warning.png")

    # ícone do app
    master = app_icon(1024)
    save(master, ICONS / "logo.png")
    save(app_icon(512), ICONS / "icon.png")
    for name, size in {
        "32x32.png": 32,
        "64x64.png": 64,
        "128x128.png": 128,
        "128x128@2x.png": 256,
        "StoreLogo.png": 50,
    }.items():
        save(app_icon(size), ICONS / name)
    for size in (30, 44, 71, 89, 107, 142, 150, 284, 310):
        save(app_icon(size), ICONS / f"Square{size}x{size}Logo.png")

    sizes = [16, 24, 32, 48, 64, 128, 256]
    app_icon(256).save(ICONS / "icon.ico", sizes=[(s, s) for s in sizes],
                       append_images=[])
    print("escrito icons/icon.ico")
    master.resize((1024, 1024)).save(ICONS / "icon.icns")
    print("escrito icons/icon.icns")

    # Android e iOS (já existiam na pasta; mantém os mesmos tamanhos)
    for f in sorted((ICONS / "android").rglob("*.png")):
        size = Image.open(f).size[0]
        if "foreground" in f.name:
            img = app_foreground(size)
        elif "round" in f.name:
            img = app_icon(size, "round")
        else:
            img = app_icon(size)
        img.save(f)
    for f in sorted((ICONS / "ios").glob("*.png")):
        size = Image.open(f).size[0]
        app_icon(size, "full").convert("RGB").save(f)
    print("Android e iOS refeitos")


if __name__ == "__main__":
    main()
