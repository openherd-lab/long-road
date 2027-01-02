"""The faces of Iron Howl's dials. Its own have thin small numbers that nobody can read while driving, so
these are ours: white on black, as large as on the blue car's. For tools/painted.py."""
import math

from PIL import Image, ImageDraw, ImageFont

FONT = "/usr/share/fonts/truetype/liberation/LiberationSansNarrow-Bold.ttf"
WHITE = (240, 237, 228)
# What they show: the most, a number each, a stroke each, what the numbers are divided by, where the needle points
# at nothing and at the most (radians to the right of upwards), and what's written below.
SPEED = (240, 40, 10, 1, (-1.867, 1.856), "km/h")
TURNS = (8000, 1000, 250, 1000, (-1.826, 2.238), "x1000")
# On the model's picture they're mirrored, and turned by so much, degrees.
TURNED = 118.6
# How large the round face is on its square, and how much finer it's drawn first.
ROUND, FINE = 0.44, 4


def face(dial, under):
    """One dial's face on what's round it in the model's picture."""
    most, number, stroke, by, (low, high), unit = dial
    side = under.size[0] * FINE
    picture = Image.new("RGB", (side, side), (5, 5, 6))
    draw = ImageDraw.Draw(picture)

    def spot(turn, far):
        return side * (0.5 + math.sin(turn) * far), side * (0.5 - math.cos(turn) * far)

    def words(text, turn, far, size):
        draw.text(spot(turn, far), text, WHITE, ImageFont.truetype(FONT, round(side * size)), anchor="mm")

    for at in range(0, most + 1, stroke):
        turn, long = low + (high - low) * at / most, at % number == 0
        draw.line([spot(turn, 0.385), spot(turn, 0.325 if long else 0.355)], WHITE, round(side * (0.014 if long else 0.007)))
        if long:
            words(str(at // by), turn, 0.255, 0.1)
    words(unit, math.pi, 0.2, 0.06)
    if dial is SPEED:
        # The model's own little needle for the fuel stays.
        words("E", -2.55, 0.345, 0.07)
        words("F", 2.55, 0.345, 0.07)
    picture = picture.transpose(Image.FLIP_LEFT_RIGHT).rotate(-TURNED, Image.BICUBIC)
    disc = Image.new("L", (side, side))
    ImageDraw.Draw(disc).ellipse([side * (0.5 - ROUND)] * 2 + [side * (0.5 + ROUND)] * 2, 255)
    whole = under.resize((side, side), Image.LANCZOS)
    whole.paste(picture, (0, 0), disc)
    return whole.resize(under.size, Image.LANCZOS)
