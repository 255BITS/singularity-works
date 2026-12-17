"""Real time screenshots and five-second frame samples in a disposable world.

Use the same test instance as hunger_live.py. Run with a fresh copy for
each take. The camera uses exact headings. Triggers use the Xbox input path.
"""
from argparse import ArgumentParser
from hunger_live import Live, pad

def quarry(g):
    """With the World Eater at the nest, drill and board the Garden."""
    g.wait(0.85)
    g.select(0)
    g.look(180, 4)
    g.wait(2.3)
    g.shot('Flock')
    before = g.mark('Start')
    g.bench('Nest')
    pad.run('pad', 'trigger', 'left', 1)
    g.wait(0.99)
    g.shot('Wind')
    g.wait(0.45)
    g.shot('Drill')
    g.wait(0.6)
    g.shot('Bite')
    g.look(-157, 9)
    g.wait(0.65)
    g.shot('Wrist')
    g.bench('Beam')
    pad.run('pad', 'trigger', 'left', 0)
    r = g.mark('Drilled')
    assert r['bored'] > before['bored'] + 10, (r, before)
    g.look(0, -16)
    g.wait(1.6)
    g.shot('Stalks')
    g.look(0, 0)
    g.wait(2.0)
    g.shot('Pip')
    g.action('l', 0.16, 3.17)
    g.shot('Garden')
    g.wait(1.2)
    g.shot('Branches')
    g.look(-14, 4)
    pad.run('pad', 'trigger', 'right', 1)
    g.wait(1.16)
    g.shot('Bolt')
    g.wait(1.23)
    g.shot('Call')
    pad.run('pad', 'trigger', 'right', 0)
    g.action('rb', 0.17, 1.44)
    g.look(28, 19)
    pad.run('pad', 'trigger', 'right', 1)
    g.wait(1.3)
    g.shot('Surface')
    g.wait(1.23)
    g.shot('Burrow')
    pad.run('pad', 'trigger', 'right', 0)
    g.action('rb', 0.17, 1.5)
    g.look(-8, 1)
    g.shot('Return')
    g.mark('Returned')

def bloom(g):
    """In a 512-tip Garden with 32,768 swallowed, double and finish."""
    if g.pos()[2] > -360:
        g.action('rb', 0.18, 0.87)
    assert g.pos()[2] < -360, g.pos()
    g.look(-6, 2)
    a = g.mark('Saved fleet')
    g.action('lb', 0.16, 0.41)
    b = g.mark('1024')
    assert b['garden']['fleet'] == 1024
    g.wait(2.9)
    g.shot('Squad')
    g.bench('Hive')
    g.look(-16, 6)
    pad.run('pad', 'trigger', 'right', 1)
    g.wait(2.0)
    g.shot('Beam')
    g.bench('Fire')
    g.shot('Sky')
    g.mark('Drill held')
    pad.run('pad', 'trigger', 'right', 0)
    g.look(-4, 3)
    g.wait(1.5)
    g.shot('Left')
    g.bench('Core')
    g.mark('Core')
    g.wait(2.8)
    g.shot('Late')
    g.mark('Finishing')
    for i in range(17):
        if g.state()[1]['garden']['eaten'] == 65536:
            break
        g.wait(1.47)
        if i == 5:
            g.shot('Crumb')
    g.shot('Gone')
    row = g.mark('Gone')
    assert row['garden']['eaten'] == 65536
    g.wait(1.65)
    g.shot('Hush')
    g.wait(3.53)
    g.shot('Smile')
    g.wait(2.78)
    g.shot('Echo')
    g.action('r', 0.17, 1.52)
    assert g.save()['space']['away']
    g.mark('Bridge')
    g.look(-16, 0)
    g.wait(0.6)
    g.shot('Patrol')
    g.bench('Orbit')
    g.look(-28, 4)
    pad.run('pad', 'trigger', 'right', 1)
    g.wait(1.21)
    g.shot('Tool')
    g.bench('Tool')
    g.shot('Cloud')
    pad.run('pad', 'trigger', 'right', 0)
    g.look(-3, 0)
    g.walk(0, -1, 1.03)
    g.shot('Flight')
    g.mark('Sky fleet')

def fifth_sky(g):
    """Resume a 1.4 run at the end of the fifth sky with all earlier upgrades."""
    g.wait(1.05)
    g.look(-16, 0)
    first = g.mark('Previous run')
    assert first['bought'] == 10 and first['drones'] == 128
    assert g.save()['space']['away']
    g.shot('Entry')
    for i in range(24):
        if g.save()['space']['layer'] >= 5:
            break
        g.wait(0.45)
    v = g.save()['space']
    assert v['layer'] == 5
    g.look(-22, 2)
    g.wait(1.24)
    g.shot('Sky')
    g.look(-27, 2)
    pad.run('pad', 'trigger', 'right', 1)
    g.wait(0.95)
    g.shot('Jaw')
    g.wait(1.82)
    g.shot('Chase')
    g.bench('Bore')
    g.look(-31, 4)
    g.wait(1.24)
    g.shot('Reef')
    g.look(-23, 3)
    g.wait(0.98)
    g.shot('Bend')
    g.wait(1.73)
    g.shot('Spire')
    g.wait(0.86)
    g.shot('Flare')
    pad.run('pad', 'trigger', 'right', 0)
    g.wait(1.0)
    v = g.save()['space']
    print('migration in flight', v['layer'], v['round'], v['choices'], flush=True)
    assert v['round'] >= 2
    g.mark('Crossed')
    g.action('l', 0.2, 1.62)
    assert not g.save()['space']['away']
    g.look(0, 2)
    g.wait(1.4)
    g.shot('Home')
    g.select(0)
    g.action('l', 0.17, 2.99)
    row = g.mark('Real planet on old save')
    assert row['garden']['active'] and row['garden']['planted']
    g.shot('Garden')
    g.look(-10, 2)
    pad.run('pad', 'trigger', 'right', 1)
    g.wait(1.89)
    g.shot('Hand')
    g.wait(1.7)
    pad.run('pad', 'trigger', 'right', 0)
    assert g.mark('Garden drill')['garden']['drilled'] > 30
SCENES = {fn.__name__: fn for fn in (quarry, bloom, fifth_sky)}
if __name__ == '__main__':
    ap = ArgumentParser(description=__doc__)
    ap.add_argument('world')
    ap.add_argument('name')
    ap.add_argument('scene', choices=SCENES)
    args = ap.parse_args()
    g = Live(args.world, args.name)
    try:
        SCENES[args.scene](g)
    finally:
        g.finish()
