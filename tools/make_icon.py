"""Draws Unplug's icon: a white USB-C plug on a black tile. Run it to rebuild assets/unplug-icon.png and rust/crates/unplug/assets/app.{png,ico}."""
from PIL import Image, ImageDraw

SS, SIZE = 4, 1024
BLACK, WHITE = (14, 14, 13, 255), (250, 248, 241, 255)
CLEAR = (0, 0, 0, 0)


def draw() -> Image.Image:
    n = SIZE * SS
    k = n / 1024
    tile = Image.new("RGBA", (n, n), CLEAR)
    d = ImageDraw.Draw(tile)
    d.rounded_rectangle([0, 0, n - 1, n - 1], radius=232 * k, fill=BLACK)
    # the plug: the shroud (a flat stadium outline) with its tongue, the moulded body, the cable
    d.rounded_rectangle([232 * k, 168 * k, 792 * k, 358 * k], radius=95 * k, fill=WHITE)
    d.rounded_rectangle([232 * k + 40 * k, 168 * k + 40 * k, 792 * k - 40 * k, 358 * k - 40 * k], radius=55 * k, fill=BLACK)
    d.rounded_rectangle([352 * k, 249 * k, 672 * k, 277 * k], radius=14 * k, fill=WHITE)
    d.rounded_rectangle([292 * k, 400 * k, 732 * k, 668 * k], radius=74 * k, fill=WHITE)
    d.rounded_rectangle([476 * k, 640 * k, 548 * k, 880 * k], radius=36 * k, fill=WHITE)
    return tile.resize((SIZE, SIZE), Image.LANCZOS)


if __name__ == "__main__":
    icon = draw()
    icon.save("rust/crates/unplug/assets/app.png")
    icon.resize((512, 512), Image.LANCZOS).save("assets/unplug-icon.png")
    icon.save("rust/crates/unplug/assets/app.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
