"""Short silent gameplay clip from Horizon's own fixed-rate renderer.

Run only in a disposable QA instance with --control and --offscreen.
The opening take needs a fresh world. For the second take finish the
campaign and load that world, already on the Mine tool.
"""
from pathlib import Path
import time
import argparse
import controller as pad


def wait_step(expected):
    deadline = time.monotonic()+45
    while time.monotonic() < deadline:
        state = pad.run("export","status")
        if state.get("active") and state.get("queued")==0 and state.get("frames_submitted")==expected:
            return
        if not state.get("active"):
            raise RuntimeError("take ended early")
        time.sleep(.045)
    raise RuntimeError("frame queue timed out")


def wait_end():
    deadline = time.monotonic()+65
    while time.monotonic()<deadline:
        state = pad.run("export","status")
        if not state.get('active'): return
        time.sleep(.1)
    raise RuntimeError('encoder still active')


def capture(name, part):
    pad.run('pad','release')
    pad.run('pad','family','xbox')
    if part=='arrival':
        from ore_run import Test
        game=Test(pad.SAVE.parents[1].name,name,True)
        game.marks=[]
        try:
            game.opening()
        finally:
            game.finish()
        return
    pad.dock()
    pad.choose(0)
    fresh = pad.state()
    if part=='branch':
        assert fresh['tier']==1 and pad.objective(fresh)==8
        assert fresh['credits']>=82 << (fresh['drill']+fresh['price'])
        pad.choose(8)
        actions = [('rest',70),('RT',8),('rest',84),('rb',38),('RT',8),('rest',159)]
    else:
        assert fresh['tier']==10
        actions=[('rest',112), ('lb',9), ('lb',12),('RT',8),('rest',52),
                 ('RT',9),('rest',20)] + [('rb',13)]*5 + [
                 ('rest',42),('RT',8),('rest',52), ('LT',8), ('LT',8),('LT',8), ('rest',92)]
    count = sum(n for _,n in actions)
    result = pad.run("export","start",name,"--size","1920x1080","--fps",30,
                     "--frames",count,"--format","encoder","--hold","--hud","--no-settle")
    print('take', result['path'], count,flush=True)
    frame=0
    for action,n in actions:
        if action in ('RT','LT'):
            side = 'right' if action=='RT' else 'left'
            pad.run('pad','trigger',side,1)
        elif action in ('lb','rb'):
            pad.run('pad',action,'tap')
        pad.run('export','step',n)
        frame += n
        if frame < count:
            wait_step(frame)
        else:
            wait_end()
        if action in ('RT','LT'):
            pad.run('pad','trigger',side,0)
        print(frame, action, flush=True)
    result=Path(result['path'])
    assert (result/'export.json').is_file()
    print('captured', [p.name for p in result.glob("*.mp4")],flush=True)


if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument('world')
    p.add_argument('name')
    p.add_argument('part',choices=['arrival','branch','garden'])
    a=p.parse_args()
    assert a.world.isalnum() and a.name.isalnum()
    pad.SAVE=pad.HOME/'saves'/a.world/'horizon-mod-data/singularity_works'
    assert (pad.SAVE/'island.txt').read_bytes()==b'SW-1\n'
    try:
        capture(a.name,a.part)
    finally:
        if pad.run('export','status').get('active'):
            pad.run('export','stop')
            wait_end()
        pad.run('pad','release')
