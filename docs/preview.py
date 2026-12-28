"""Render the actual Linux skin as a looping README preview."""
import math
from pathlib import Path
import cairo
from PIL import Image

root = Path(__file__).resolve().parents[1]
exec((root / "src/skins/penguin.py").read_text())
frames = []
for frame in range(60):
    t = frame / 15
    surface = cairo.ImageSurface(cairo.FORMAT_ARGB32, 1440, 288)
    c = cairo.Context(surface)
    c.set_source_rgb(.075,.118,.15)
    c.paint()
    c.scale(2,2)
    for i, (mode, label) in enumerate([("sleep","Sleep"),("walk","Work"),("thinking","Thinking"),("wait","Question")]):
        x = i * 180 + 90
        c.save()
        c.set_source_rgb(.75,.88,.92)
        c.select_font_face("sans",cairo.FONT_SLANT_NORMAL,cairo.FONT_WEIGHT_BOLD)
        c.set_font_size(14)
        c.move_to(x-c.text_extents(label).width/2,126)
        c.show_text(label)
        walk = mode == "walk"
        angle = math.pi*t/2
        step = math.sin(4*math.pi*t) if walk else 0
        direction = -1 if walk and math.cos(angle)<0 else 1
        c.translate(x+(36*math.sin(angle) if walk else 0),101)
        c.scale(.64*direction,.83)
        draw_pet(c,t,step,mode=="sleep",int(mode=="wait"),mode if i>=2 else "",direction)
        c.restore()
    im = Image.frombytes("RGB", (1440,288),bytes(surface.get_data()),"raw","BGRX")
    frames.append(im.resize((720,144),Image.Resampling.LANCZOS))
frames[0].save(root/"docs/pip.gif",save_all=True,append_images=frames[1:],duration=[70,70,60]*20,loop=0)
