"""Switch two workshop histories across a client restart with RT held.

Use a disposable copy of a paused first-tier workshop positioned at Pick.
Start with a parked slot that has never been used. Only the temporary lab
directory receives the comparison data. No save file is written by the test.
"""
import argparse
import json
import time
import controller as pad


def press(button, duration=.16):
    if button in ('lb','rb'):
        pad.run('pad',button,'tap')
        time.sleep(.19)
    else:
        pad.trigger(button=='r',duration)


def snapshot():
    s=pad.state()
    s.pop('active_ticks')
    return s


def switch(steps):
    assert pad.slot()==0
    press('l')
    time.sleep(.30)
    press('lb')
    press('lb')
    assert pad.slot()==7
    press('r')
    for _ in range(steps):press('lb')
    press('r',1.15)
    time.sleep(.62)
    assert pad.slot()==0


def face():
    return [pad.run('block',0,98,z)['block'].split(':')[-1] for z in [-19,-20,-21]]


def verify(world,resume):
    pad.SAVE=pad.HOME/'saves'/world/'horizon-mod-data/singularity_works'
    assert (pad.SAVE/'island.txt').read_bytes()==b'SW-1\n'
    pad.run('pad','release')
    pad.run('pad','family','xbox')
    directory=pad.RUNTIME/('compare-'+world)
    directory.mkdir(exist_ok=True)
    a,b=directory/'a',directory/'b'
    if not resume:
        s=snapshot()
        assert s['pit']['away']==1 and s['pit']['paused'] and s['drones']==1
        assert not s['tier'] and pad.objective(s)==8
        a.write_text(json.dumps(dict(state=s,face=face())))
        switch(2)
        assert not snapshot()['pit']['hand']
        assert face()==['copper_ore','copper_ore','nether_quartz_ore']
        press('r',1.82)
        t=snapshot()
        assert t['pit']['hand']==3 and t['pit']['samples']==3 and t['cargo']==[8,4,0,0]
        assert face()==['air']*3
        b.write_text(json.dumps(t))
        print('B has three hand cuts. Quit and reopen the same lab world.')
        return
    assert snapshot()==json.loads(b.read_text()) and face()==['air']*3
    switch(1)
    press('lb')
    assert pad.slot()==8
    s=snapshot()
    original=json.loads(a.read_text())
    assert face()==original['face']
    original['state']['pit']['away']=0
    assert s==original['state'],[k for k,v in s.items() if v!=original['state'].get(k)]
    print('Both passed, all ledger fields and first seam intact.',flush=True)
    press('r')
    time.sleep(.67)
    t=snapshot()
    assert t['tier']==1 and t['drones']==1 and t['pit']==s['pit']
    print('Copper mill bought using the existing balance. No changes to the pit.')


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('world')
    parser.add_argument('--resume',action='store_true')
    a=parser.parse_args()
    assert a.world.isalnum()
    try:
        verify(a.world,a.resume)
    finally:
        pad.run('pad','release')
