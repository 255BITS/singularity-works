"""End-to-end, read-only inspection and controller actions in a disposable world.

Run alongside Horizon's control socket. Never copy or change save pages.
Use a fresh world for 'opening', then that world's on-disk save for
'garden', 'grow', 'finish' and 'orbit'. 'quarry' is an alternate route
from 'opening' which exhausts the island before leaving it.
"""
import argparse
import math
from supper_run import Cove,pad

def volume(x1,y1,z1,x2,y2,z2,depth=6):
    """Read actual client blocks during a held simulation step."""
    cells={}
    for z in range(z1,z2+1,depth):
        for x,y,c,name in pad.run('blocks',x1,y1,z,x2,y2,min(z2,z+depth-1))['blocks']:
            cells[x,y,c]=name
    return cells

def planet():
    return volume(-15,66,-350,45,126,-290)

def check_cells(row,original=None):
    w=row['garden']
    current=planet()
    lag=len(current)+w['cut']-65536
    print('actual blocks',len(current),'materials',len(set(current.values())),'client lag',lag,flush=True)
    if not w['cut'] or w['eaten']==65536:assert lag==0
    else:assert 0<=lag<=152  # Two ticks of 32 cutters and up to one 88-block strike.
    if original is not None:
        assert all(original.get(p)==v for p,v in current.items())
    return current

def opening(g):
    g.mine()
    g.offer()
    g.drone()
    g.look(-151,8)
    g.select(0)
    g.action('l',4.,.5)
    assert g.mark('Drilled')['bored']>0
    g.upgrades()

def garden(g):
    g.look(0,1)
    g.select(0)
    # Wait for the new region to reach the client, inside the grace
    # period before the first work order. A held frame stalls chunk sync.
    g.action('l',.15,1.17)
    # The server can finish writing the last chunk before the client
    # receives that chunk. Let packets arrive before the full census.
    for _ in range(10):
        if g.state()[1]['garden']['planted'] and len(planet())==65536:
            break
        g.wait(.10)
    row=g.mark('World planted')
    assert row['garden']['planted'] and row['garden']['active'] and row['garden']['cut']==0
    original=check_cells(row)
    assert len(set(original.values()))>=18
    g.wait(2.19)
    g.look(-14,3)
    g.action('r',5.1,.33)
    row=g.mark('Cut into the ocean')
    check_cells(row,original)
    assert row['garden']['drilled']>35
    g.action('rb',.19,.79)
    assert g.pos()[2]>-360
    g.look(49,32)
    g.action('r',2.75,.49)
    g.mark('Boots on the surface')
    g.action('rb',.2,.78)
    assert g.pos()[2]<-375
    g.look(-4,3)
    g.mark('Recalled')

def grow(g,limit=32768):
    g.wait(.72)
    assert g.pos()[2]<-375, g.pos()
    row=g.mark('Resumed on platform')
    check_cells(row)
    g.look(-16,6)
    pad.run('pad','trigger','right',1)
    for j in range(165):
        w=g.state()[1]['garden']
        if w['eaten']>=limit:break
        if w['rank']<3 and w['eaten']>=[4096,16384,32768][w['rank']]:
            g.action('lb',.15,.23)
            r=g.mark('Double the swarm')
            assert r['garden']['rank']==w['rank']+1
            check_cells(r)
        if j%6==0:g.mark('Vein')
        g.look(-14+math.cos(j*.75)*11,4+math.sin(j*.75)*13)
        g.wait(4.04)
    else:raise AssertionError('planet did not finish')
    pad.run('pad','trigger','right',0)
    g.look(-4,4)
    g.wait(.27)
    row=g.mark('Crossed '+str(limit))
    check_cells(row)
    assert row['garden']['drilled']>100

def end(g):
    g.wait(6.8)
    row=g.mark('Swallowed the planet')
    assert row['garden']['eaten']==65536
    assert not check_cells(row)
    g.action('r',.15,1.65)
    s,h=g.state()
    assert s['space']['away'] and not h['garden']['active']
    assert 223.9<=g.pos()[1]<224.1
    g.mark('Sky bridge')

def quarry(g):
    g.look(180,4)
    g.select(0)
    pad.run('pad','trigger','left',1)
    for yaw,pitch in [(180,6),(-158,8),(153,12),(-170,10),(150,6),(172,16),(-159,14)]:
        g.look(yaw,pitch)
        g.wait(4.5)
    pad.run('pad','trigger','left',0)
    g.mark('Swept the quarry')
    prior=0
    for j in range(52):
        g.wait(9.)
        s,h=g.state()
        r=s['pit']['cut']+h['gnaw']+h['bored']
        if j%4==0:g.mark('Extraction')
        if r==prior and not h['buffer'] and all(d['stage']==0 for d in s['pit']['fleet']):break
        prior=r
    else:raise AssertionError('island did not clear')
    remaining=volume(-20,82,-46,20,115,-15,4)
    row=g.mark('Quarry empty')
    print('quarry removed',r,'remaining',len(remaining),'hand drill',row['drilled'],flush=True)
    assert r==16994 and len(remaining)==1120 and row['drilled']>180
    g.look(180,29)
    g.walk(0,1,2.41)
    assert g.pos()[1]<90
    g.mark('Floor')
    g.look(180,-82)
    g.action('l',1.35,1.45)
    assert abs(g.pos()[2]+10.5)<.65
    g.mark('Recalled')

def whole(g):
    """A full extraction in a single uninterrupted view from the deck."""
    g.look(0,1)
    g.select(0)
    g.wait(2.2)
    g.action('l',.16,1.08)
    for i in range(10):
        if g.state()[1]['garden']['planted'] and len(planet())==65536: break
        g.wait(.12)
    a = g.mark('Unbroken')
    assert a['garden']['planted'] and a['garden']['cut']==0
    original = check_cells(a)
    assert len(original)==65536 and len(set(original.values()))==22
    g.wait(4.3)
    b=g.mark('First impact')
    assert b['garden']['cut']>0
    start=g.pos()
    last=a['garden']['cut']
    idle=0
    for n in range(134):
        p=g.state()[1]['garden']
        print('course',g.frames,p['rank'],p['cut'],p['drilled'],p['eaten'],flush=True)
        if p['eaten']==65536: break
        idle=idle+1 if last==p['cut'] else 0
        assert idle < 4
        last=p['cut']
        assert g.pos()==start
        if p['rank']<3 and p['eaten']>=[4096,16384,32768][p['rank']]:
            g.action('lb',.17,.49)
            r=g.mark('Upgrade')
            assert r['garden']['rank']==p['rank']+1
            check_cells(r,original)
            g.wait(3.31)
        elif n%5 in (1,2):
            g.action('r',2.65,.23)
        else:
            g.wait(2.97)
    else:raise AssertionError("planet did not finish")
    z=g.mark("Last delivery")
    assert z['garden']['rank']==3 and z['garden']['drilled']>100
    assert not check_cells(z,original)
    g.wait(10.65)
    g.mark('Salute')
    g.action('r',.17,2.43)
    assert g.save()['space']['away']
    g.mark('Next sky')
    g.wait(5.05)

def run(g,scene):
    if scene=='whole':whole(g)
    if scene in ('opening','full'):opening(g)
    if scene in ('garden','full'):garden(g)
    if scene=='grow':grow(g)
    if scene=='quarry':quarry(g)
    if scene in ('finish','full'):
        grow(g,65536)
        end(g)
    if scene in ('orbit','full'):g.orbit()

if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('world')
    ap.add_argument('name')
    ap.add_argument('scene',choices=('opening','garden','grow','finish','quarry','orbit','whole','full'))
    ap.add_argument('--film',action='store_true',help='capture at 1080p30 instead of 320x180 at 20 fps')
    ap.add_argument('--stick',action='store_true')
    args=ap.parse_args()
    game=Cove(args.world,args.name,film=args.film,stick=args.stick)
    try:run(game,args.scene)
    finally:game.finish()

