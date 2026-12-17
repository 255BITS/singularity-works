"""Render a chart of the actual exported generator outputs with NumPy and Pycairo."""
import cairo
import math
from pathlib import Path
from verify import evaluate, NAMES

panels = [
    ('appetite', 'Recent meals and next craving'),
    ('charter', 'Portion size and boost length'),
    ('forage', 'Hunger and stack preference'),
    ('reach', 'Food source and time to grab'),
    ('grip', 'Closing pressure and twist'),
    ('pull', 'Hunger and pull strength'),
    ('reflex', 'Approach and reaching arm'),
    ('rapture', 'Trigger and intensity of joy'),

    ('writhe', 'Measured fold and phase'),
    ('tendril', 'Curl and arm length'),
    ('gaze', 'Eyes around the mask'),
    ('pulse', 'Pulse rate and pitch'),
    ('dentition', 'Two rows of teeth'),
    ('gullet', 'Folds inside the throat'),
    ('bloom', 'Shape of the heart'),
    ('chord', 'Pairs of musical notes'),

    ('geode', 'Mineral family and grade'),
    ('vein', 'Branching seams'),
    ('fracture', 'Chip direction and lift'),
    ('prospector', 'Local rock and drone target'),
    ('swarm', 'Bank angle and altitude'),
    ('instinct', 'Current need and boost'),
    ('weather', 'Growth effect and duration'),
    ('roots', 'Ripples under the nest'),

    ('resonance', 'Trails behind each bite'),
    ('vortex', 'Dust spiraling into Pip'),
    ('lattice', 'Growth sparks'),
    ('aurora', 'Ribbons over the island'),
    ('approval', 'Last choice and prediction'),
    ('nursery', 'Arms of a galaxy'),
    ('rift', 'Splits and orbital rocks'),
    ('eclipse', 'Light around the last meal'),
]
assert sorted(k for k, _ in panels) == sorted(NAMES)
W, H = 3110, 1946
surface = cairo.ImageSurface(cairo.FORMAT_RGB24, W, H)
ctx = cairo.Context(surface)
TAU = math.tau


def pen(hex_color, opacity=1.):
    rgb = tuple(x/255 for x in bytes.fromhex(hex_color))
    ctx.set_source_rgba(*rgb, opacity)


def label(x, y, words, size, color, strong=False, right=False):
    pen(color)
    weight = cairo.FONT_WEIGHT_BOLD if strong else cairo.FONT_WEIGHT_NORMAL
    ctx.select_font_face('Lato', cairo.FONT_SLANT_NORMAL, weight)
    ctx.set_font_size(size)
    box = ctx.text_extents(words)
    if right:
        x -= box.x_advance
    ctx.move_to(x, y)
    ctx.show_text(words)


def tile(x, y, w, h, r, c):
    pen(c)
    ctx.new_sub_path()
    for i, (u, v) in enumerate([(x+w-r,y+r),(x+w-r,y+h-r),(x+r,y+h-r),(x+r,y+r)]):
        ctx.arc(u,v,r,(i-1)*TAU/4,i*TAU/4)
    ctx.close_path()
    ctx.fill()


def line(x, y, x2, y2, color, width=1., opacity=1.):
    pen(color,opacity)
    ctx.set_line_width(width)
    ctx.move_to(x,y)
    ctx.line_to(x2,y2)
    ctx.stroke()


gold, mint, purple = 'FFC573','6EEFD4','BDADFF'
bright, soft = 'FFF8EB','C0D1E0'
pen('0B1323')
ctx.paint()
label(55,52,'S I N G U L A R I T Y    W O R K S',18,mint,True)
label(55,117,"Inside Pip’s world",58,bright,True)
label(55,159,'Each dot is one output from a trained generator. Clusters reveal which outcomes tend to occur together.',25,soft)
label(W-55,66,'32 generators',28,bright,True,True)
label(W-55,103,'1,536 learned particles per model',22,mint,False,True)

for row, (color, category) in enumerate([(mint,'HUNGER AND REACH'),(gold,'ANATOMY AND VOICE'),(purple,'MINING AND MACHINES'),('FF9473','LIGHT AND ORBIT')]):
    top = 194 + row*416
    label(56,top+21,category,19,color,True)
    line(80+ctx.text_extents(category).x_advance,top+14,W-55,top+14,color,1,.35)
    for col in range(8):
        i=8*row+col
        k, detail = panels[i]
        _,points=evaluate(k)
        points=points.clip(-1.15,1.15)  # Net::draw applies this bound in game.
        x=54+col*377
        y=top+39
        tile(x,y,361,356,20,'142238')
        label(x+22,y+41,k.capitalize(),28,bright,True)
        label(x+337,y+39,f'{i+1:02}',18,color,True,True)
        label(x+22,y+71,detail,20,soft)
        cx,cy=x+180.5,y+212
        for shift in (-108,-54,0,54,108):
            a = .2 if shift==0 else .065
            line(cx+shift,cy-119,cx+shift,cy+119,soft,1,a)
            line(cx-119,cy+shift,cx+119,cy+shift,soft,1,a)
        ctx.save()
        ctx.rectangle(x+12,y+81,337,269)
        ctx.clip()
        for a,b in points:
            pen(color,.48)
            ctx.arc(cx+float(a)*108,cy-float(b)*108,1.88,0,TAU)
            ctx.fill()
        ctx.restore()
line(55,1872,W-55,1872,'374962')
label(55,1915,'Both axes use the game’s ±1.15 limit. Each grid step is 0.5. The center marks zero.',21,soft)
label(W-55,1915,'ParticleGAN   /   unified_v20',20,mint,True,True)
surface.write_to_png(str(Path(__file__).with_name('patterns.png')))
