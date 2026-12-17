"""Replay both controller tests in the real client using its fixed 20 Hz export clock.

Uses Horizon's offscreen export, a small diagnostic movie and ordinary pad inputs.
This is a functional test. Only normally paced sessions measure performance.
"""
import argparse
import time
import math
import shutil
import controller as pad
import garden
from clip import wait_end


class Clock:
    def __init__(self):
        self.frame = 0

    def sleep(self, seconds):
        # 20 frames/s, one simulation tick per frame. Checkpoint polling
        # can cover half a second at a time while the trigger stays held.
        ticks = 12 if seconds in (.31, .32) else max(2, math.ceil(seconds*20))
        self.frame += ticks
        pad.run('export','step',ticks)
        deadline = time.monotonic()+20
        while time.monotonic()<deadline:
            state = pad.run('export','status')
            if not state.get('active'):
                raise RuntimeError('export clock stopped')
            if state['held'] and state['queued']==0 and state['frames_submitted']==self.frame:
                return
            time.sleep(.003)
        raise RuntimeError('frame timeout')


def check_run(world,name,snapshots=False):
    assert name.isalnum() and world.isalnum()
    pad.SAVE=pad.HOME/'saves'/world/'horizon-mod-data/singularity_works'
    assert (pad.SAVE/'island.txt').read_bytes()==b'SW-1\n'
    assert pad.slot()==0
    clock=Clock()
    # Route only the test scripts' delays to the rendering clock. The
    # engine and all game data stay untouched.
    pad.time=clock
    garden.time=clock
    def capture(marker):
        print(f' [frame {clock.frame}, {marker}]',end='',flush=True)
        if snapshots and (marker.startswith(('phase-','plan-')) or marker=='garden-40'):
            dest=pad.RUNTIME/name/marker
            dest.mkdir(parents=True,exist_ok=True)
            pad.state()
            pad.snapshot(dest)
            shutil.copyfile(pad.SAVE/'island.txt',dest/'island.txt')
    pad.capture=capture
    pad.run('export','start',name,'--size','320x180','--fps',20,'--frames',65000,
            '--hold','--format','encoder','--hud','--no-settle')
    try:
        # Mine the real seam, then use a mix of drone and core income.
        clock.sleep(.4)
        if pad.state()['tier']<10:
            pad.campaign(10)
        pad.choose(0)
        garden.run(40)
        s=pad.state()
        assert s['tier']==10 and s['stars']==40 and s['price']+s['stars']+s['drill']==90
        assert len(s['choices'])==5 and min(s['choices'])>=1
        assert s['total_misses']==0
        print('verified', {k:s[k] for k in ('tier','stars','taps','feeds','bonds','shipments','scans','work','choices')})
    finally:
        if pad.run('export','status').get('active'):
            pad.run('export','stop')
            wait_end()
        pad.run('pad','release')


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('world')
    parser.add_argument('name')
    parser.add_argument('--snapshots',action='store_true',help='Keep earned milestones in the QA runtime directory')
    args=parser.parse_args()
    check_run(args.world, args.name, args.snapshots)
