"""Controller tests and game-speed film takes for the living jaw.

Use only disposable Horizon worlds. Copy the whole closed world if a
second take is needed. No scene writes a save or invents any inventory.
"""
import argparse
import math
from supper_run import Cove, pad
from swarm_run import check_cells, planet


def gifts(g):
    """Stop just before the last ten hand cuts in a new world."""
    g.mine()
    g.offer()
    assert g.mark('Before tending')['bought'] == 2


def stages(g):
    """From gifts, unlock every jaw by playing with the pad."""
    assert g.mark('Start')['bought'] == 2
    g.drone()
    g.select(0)
    impacts = []
    for tier, (yaw, pitch) in enumerate([
        (-151, 8), (179, 4), (-163, 6), (160, 5), (-167, 9),
        (150, 6), (-157, 7), (178, 8)
    ], 3):
        level = g.mark('Jaw ' + str(tier))
        assert level['bought'] == tier
        assert level['drones'] == 1 << (tier - 3)
        g.look(yaw, pitch)
        g.wait(.54)
        g.action('l', 4.31 if tier < 10 else 6.38, .54)
        row = g.mark('Bite ' + str(tier))
        impact = row['bored'] - level['bored']
        print('cut', tier, impact, flush=True)
        impacts.append(impact)
        g.look(0, -3)
        g.wait(1.4)
        if tier == 10:
            break
        for _ in range(60):
            if g.state()[1]['credits'] >= 1 << tier:
                break
            g.wait(1.05)
        else:
            raise AssertionError('no growth')
        g.action('r', .17, 1.76)
    assert impacts[0] > 0 and max(impacts[-3:]) > impacts[0]
    assert g.mark('All eight jaws')['bought'] == 10


def sweep(g):
    """From a closed World Eater save, test the open face and overhang."""
    g.select(0)
    g.look(0, -8)
    g.wait(3.18)
    before = g.mark('Waiting')
    assert before['bought'] == 10
    g.look(180, 4)
    g.wait(1.7)
    for j, (yaw, pitch) in enumerate([(180, 4), (-157, 8), (155, 13)]):
        g.look(yaw, pitch)
        g.action('l', 4.9, .78)
        g.mark('Face ' + str(j))
    g.look(0, -3)
    g.wait(2.35)
    after = g.mark('Lifted')
    assert after['bored'] - before['bored'] >= 100


def beach(g):
    """From a World Eater save, capture the first bite and surface view."""
    g.select(0)
    g.look(0, 1)
    g.wait(2.4)
    g.action('l', .17, 1.14)
    for _ in range(12):
        if g.state()[1]['garden']['planted'] and len(planet()) == 65536:
            break
        g.wait(.12)
    zero = g.mark('Planted')
    original = check_cells(zero)
    assert len(original) == 65536
    g.wait(5.35)
    g.look(-11, 1.5)
    g.action('r', 5.35, 1.15)
    first = g.mark('Platform drill')
    assert first['garden']['drilled'] > 40
    g.action('rb', .18, .99)
    assert g.pos()[2] > -360
    g.look(28, 16)
    g.wait(.8)
    g.action('r', 5.6, 1.1)
    g.mark('Bottom of the cut')
    g.action('rb', .17, 1.1)
    g.look(-4, 2)
    g.wait(3.35)
    finish = g.mark('Back on the bridge')
    assert finish['garden']['drilled'] > first['garden']['drilled']
    check_cells(finish, original)


def bloom(g):
    """Resume a 512-tip world after 32,768 deliveries. Buy the last doubling."""
    g.look(-6, 3)
    g.wait(1.9)
    start = g.mark('512 tips')
    assert start['garden']['rank'] == 2
    g.action('lb', .16, 3.47)
    assert g.mark('All tips')['garden']['fleet'] == 1024
    g.look(-12, 4)
    for j in range(5):
        if g.state()[1]['garden']['cut'] >= 61500:
            break
        g.action('r', 2.47, .12)
        g.mark('Jaw firing')
        g.look(-11 + math.sin(j*1.4)*9, 3 + math.cos(j)*7)
    g.look(-5, 3)
    for _ in range(25):
        if g.state()[1]['garden']['eaten'] == 65536:
            break
        g.wait(1.34)
    last = g.mark('Last swallow')
    assert last['garden']['eaten'] == 65536
    assert last['garden']['drilled'] > start['garden']['drilled']
    assert not check_cells(last)
    g.wait(9.8)
    g.mark('All eyes')
    g.action('r', .18, 2.1)
    assert g.save()['space']['away']
    g.look(-16, 0)
    g.wait(4.2)
    g.look(-25, 1)
    g.action('r', 9.2, .83)
    g.mark('In orbit')


SCENES = {fn.__name__: fn for fn in (gifts, stages, sweep, beach, bloom)}

if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('world')
    parser.add_argument('name')
    parser.add_argument('scene', choices=SCENES)
    parser.add_argument('--film', action='store_true')
    parser.add_argument('--stick', action='store_true')
    args = parser.parse_args()
    game = Cove(args.world, args.name, film=args.film, stick=args.stick)
    try:
        SCENES[args.scene](game)
    finally:
        game.finish()
