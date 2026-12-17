"""Record one real orbital harvest from an earned checkpoint.

Horizon supplies a fixed camera and a 30 fps export clock. Only controller
buttons drive the harvest. Scenes leave the next area or ending intact.
"""
import argparse
from below_run import Session
from orbit_run import volume, SEED, ROUTES
import controller as pad


def harvest(game, mode):
    # Loading an earned start-of-sky save defaults to the leftmost lane.
    game.wait(2.7)
    s=game.save()
    q=s['pit']
    v=s['space']
    z=v['layer']
    assert v['away'] and not v['round'] and not v['haul']
    assert len(volume())==1024
    lane = 0
    for n in range(10):
        selection = ROUTES[z] if mode=='relic' or n in (4,8) else (
            3 if mode=='smile' else [1,2,3,0,1,3,1,2,0,3][n])
        count=(selection-lane)%4
        for _ in range(min(count,4-count)):
            game.action('rb' if count<3 else 'lb',.16,.21)
        lane=selection
        start=game.frames
        game.action('r',.17,.17)
        linked=False
        for _ in range(30):
            game.wait(.23)
            st=game.save()['space']
            if st['round']==n+1:
                break
            h=st['haul']
            assert h and h['lane']==lane
            if h['phase']==2 and not linked and h['tick']>=6:
                game.action('r',.10,.06)
                linked=True
        else:raise AssertionError('return failed')
        print(start,'sky',z,'order',lane,'round',st['round'],'land',game.frames,
              'links',st['links'],'relics',st['relics'],flush=True)
        assert game.save()['pit']==q
        if n<9:game.wait(1.52 if n in (3,7,8) else .93)
    assert st['round']==10 and set(volume())=={SEED}
    game.wait(6.65)
    if z==8:
        # Record the unspoiled choice and both alternate outcomes for QA.
        assert not game.save()['space']['outcome']
        print('choice',game.frames,flush=True)
        game.action('rb',.14,1.86)
        game.action('r',.15,9.66)
        assert game.save()['space']['outcome']==2
        game.action('r',.16,1.4)
        game.action('r',.16,9.4)
        assert game.save()['space']['endings']==3 and not volume()
    elif s['tier']<10:
        game.action('r',.17,2.)
        assert not game.save()['space']['away']


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('world')
    parser.add_argument('name')
    parser.add_argument('mode',choices=['relic','choices','smile'])
    parser.add_argument('--film',action='store_true')
    a=parser.parse_args()
    game=Session(a.world,a.name,a.film)
    try:
        harvest(game,a.mode)
    finally:
        game.finish()
