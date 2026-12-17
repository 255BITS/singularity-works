"""Plot the measured test errors and every training checkpoint for four roles."""
import json
import math
import cairo
from pathlib import Path

HERE = Path(__file__).resolve().parent
stats = json.loads((HERE/'audit.json').read_text())
rows = stats['models']
data = {r['name']:r for r in rows}
image = cairo.ImageSurface(cairo.FORMAT_RGB24,2340,1720)
ctx = cairo.Context(image)
navy, body, dim, grid = '0A1324','F9F6EC','BDCCE2','283851'
gold, mint, rose = 'FFC670','69EACF','F795AC'


def pen(c,alpha=1.):
    ctx.set_source_rgba(*(v/255 for v in bytes.fromhex(c)),alpha)


def label(x,y,t,size,color=body,bold=False,right=False):
    pen(color)
    ctx.select_font_face('Lato',cairo.FONT_SLANT_NORMAL,
                         cairo.FONT_WEIGHT_BOLD if bold else cairo.FONT_WEIGHT_NORMAL)
    ctx.set_font_size(size)
    if right:
        x -= ctx.text_extents(t).x_advance
    ctx.move_to(x,y)
    ctx.show_text(t)


def line(x0,y0,x1,y1,c,w=1):
    pen(c)
    ctx.set_line_width(w)
    ctx.move_to(x0,y0)
    ctx.line_to(x1,y1)
    ctx.stroke()


def dot(x,y,c,r):
    pen(c)
    ctx.arc(x,y,r,0,math.tau)
    ctx.fill()


pen(navy)
ctx.paint()
label(59,59,'S I N G U L A R I T Y    W O R K S       /       H U N G E R                                     P A R T I C L E G A N',19,mint,True)
label(57,131,'How closely do the models match their targets?',55,body,True)
def change(row):
    return 100*(1-row['test_after']/row['test_before'])
def caption(key,phrase):
    m=stats[key]
    return f"{phrase}    {m['test_before']:.5f}  →  {m['test_after']:.5f}     ({change(m):.1f}% lower)"
label(59,190,caption('returning','24 models vs. version 1.3'),28,body)
label(1220,190,caption('new','8 new models vs. step 200'),28,body)
line(58,227,2280,227,grid,2)
label(59,286,'Test error by model',34,body,True)
label(1220,286,'Validation error during training',34,body,True)
for x,c,s in [(68,rose,'Baseline'),(278,mint,'Shipped weights')]:
    dot(x,333,c,7)
    label(x+18,341,s,22,dim)
label(1220,340,'The white points mark the selected checkpoint in each phase.',22,dim)
left,right=258,866
def xx(value):
    return left+math.log10(max(.0005,value)/.0005)/math.log10(.16/.0005)*(right-left)
for score in [.0005,.001,.002,.005,.01,.02,.05,.1]:
    x=xx(score)
    line(x,391,x,1540,grid,1.5)
    label(x+20,383,f'{score:g}',17,dim,right=True)
label(1016,383,'Final',20,mint,True,True)
label(1149,383,'Change',20,dim,True,True)
y=416
for ref,text in [('1.3.0','RETURNING'),('step 200','NEW')]:
    label(59,y,text,18,rose,True)
    y+=33
    for row in sorted([r for r in rows if r['baseline_source']==ref],key=lambda r:r['name']):
        label(59,y+7,row['name'].capitalize(),23)
        a,b=(xx(row[k]) for k in ('test_before','test_after'))
        line(b,y,a,y,'596781',3.5)
        dot(a,y,rose,6.7)
        dot(b,y,mint,7.5)
        label(1016,y+7,f"{row['test_after']:.5f}",22,mint,True,True)
        label(1149,y+7,f"{-change(row):+.1f}%",21,body,False,True)
        y+=33
    y+=18
line(1180,267,1180,1570,grid,2)
phases=[('ParticleGAN',6000,1301,1654,gold),('First fit',1800,1692,1853,rose),
        ('Balance',1200,1890,2023,'B7A7F5'),('Final fit',2400,2060,2277,mint)]
for name,n,x0,x1,c in phases:
    label(x0,393,name,22,c,True)
    label(x0,1555,'0',18,dim)
    label(x1,1555,f'{n:,}',18,dim,right=True)
for i,name in enumerate(('prospector','writhe','grip','pull')):
    r=data[name]
    y=439+i*280
    source={'previous':'refined version 1.3','adversarial':'refined ParticleGAN run',
            'baseline':'original weights'}[r['source']]
    label(1220,y,name.capitalize(),24,body,True)
    label(2278,y,source,20,dim,right=True)
    y+=17
    def yy(value):
        return y+math.log10(.2/value)*79
    for v in [.1,.03,.01,.003,.001]:
        pos=yy(v)
        label(1286,pos+6,f'{v:.3f}',17,dim,right=True)
        line(1300,pos,2276,pos,grid,1.25)
    traces=[r['validation_gan'],r['validation_calibration'],r['balance']['trace'],r['continuation']['trace']]
    for (_,steps,x0,x1,c),curve in zip(phases,traces):
        coords=[(x0+n/steps*(x1-x0),yy(v)) for n,v in curve]
        for a,b in zip(coords,coords[1:]):
            line(*a,*b,c,2.5)
        for a in coords:
            dot(*a,c,2.1)
        a=max(coords,key=lambda pair:pair[1])
        dot(*a,body,6.2)
        dot(*a,c,3.4)
        line(x0,y+204,x1,y+204,grid,1.5)
line(58,1590,2280,1590,grid,2)
label(59,1636,'Lower is better. Both charts use a log scale. The right-hand curves use separate validation samples for selection.',23,dim)
label(59,1680,f"Each test compares all {stats['particles']:,} learned particles to {stats['reference_count']:,} fresh examples along {stats['axes']} directions.",23,dim)
label(2280,1680,'Mean projected Wasserstein distance',22,mint,True,True)
image.write_to_png(str(HERE/'progress.png'))
