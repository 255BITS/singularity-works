"""Follow the final workshop with a real-controller run through all 40 stars.

Run beside controller.py on the same private test socket. The checkpoint is
read-only here. Each star must be paid for by the production economy.
"""
from pathlib import Path
import argparse
import time
import controller as pad

def run(until):
    pad.run('pad','release')
    pad.run('pad','family','xbox')
    pad.dock()
    pad.choose(0)
    while True:
        state = pad.state()
        assert state['tier']==10, 'reach the Singularity first'
        n = state['stars']
        power=state['drill']+state['price']+n
        assert power==n+50
        print(f'{n} stars  2^{power}  {state["taps"]} strikes  {state["work"]} cycles',flush=True)
        if n>=until: return
        cost=256<<power
        if state['credits']<cost:
            pad.choose(0)
            pad.run('pad','trigger','right',1)
            try:
                for _ in range(165):
                    s = pad.state()
                    cargo=sum(s['cargo']) << (s['price']+s['stars'])
                    if s['credits']+cargo>=cost:
                        break
                    time.sleep(.31)
                else:
                    raise RuntimeError('no progress')
            finally:
                pad.run('pad','trigger','right',0)
                time.sleep(.16)
            if pad.state()['credits']<cost:
                pad.trigger(False)
                time.sleep(.2)
        assert pad.state()['credits']>=cost, 'still short'
        pad.choose(8)
        pad.trigger()
        time.sleep(.21)
        assert pad.state()['stars']==n+1, 'purchase failed'
        pad.choose(0)
        if n+1 in [2,8,16,32,40]:
            time.sleep(2.7)
            pad.capture(f'garden-{n+1}')

if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('world')
    parser.add_argument('--until',type=int,choices=range(1,41),default=40)
    opt=parser.parse_args()
    assert opt.world.isalnum()
    pad.SAVE=pad.HOME/'saves'/opt.world/'horizon-mod-data/singularity_works'
    assert (pad.SAVE/'island.txt').read_bytes()==b'SW-1\n'
    try:
        run(opt.until)
    finally:
        pad.run('pad','release')
