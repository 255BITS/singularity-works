"""One-shot integrated Horizon smoke test for a disposable local QA world.
Requires a running test instance with the private --control socket. Only
reads its checkpoints. Drives controller inputs, never awards items or money.
"""
from pathlib import Path
import subprocess
import json
import gzip
import os
import sys
import time
import argparse

RUNTIME = Path(os.environ.get('XDG_RUNTIME_DIR') or f'/run/user/{os.getuid()}') / 'works-lab'
HOME = Path.home()/'.local/share/horizon/instances/singularity-qa'
CTL = Path.home()/'.local/share/horizon-launcher/versions/nightly-2026-12-13-7ec3f5b/horizon-ctl'
MAPPING=['Mine','Feed','Drill','Price','Drone','Orders','Quarry','Rig','Build']

def run(*argv):
    p=subprocess.run([CTL,'--socket',RUNTIME/'works.sock',*map(str,argv)],capture_output=True,text=True,timeout=12)
    if p.returncode:
        raise RuntimeError(p.stderr[:250])
    return json.loads(p.stdout)

def trigger(right=True,duration=.135):
    side='right' if right else 'left'
    run('pad','trigger',side,1)
    time.sleep(duration)
    run('pad','trigger',side,0)
    time.sleep(.12)

def slot():
    return int(run('status')['selected'])-1

def choose(n):
    for _ in range(5):
        now=slot()
        if now==n:return
        dist=(n-now)%9
        for _ in range(min(dist,9-dist)):
            run('pad','rb' if dist<=4 else 'lb','tap')
            time.sleep(.105)
        time.sleep(.12)
    raise RuntimeError(f'Cannot select {MAPPING[n]} from {slot()}')

def entries():
    # Extract only the mod's original byte arrays, without rebuilding the
    # JSON or changing checksums. Studio scores are separate from saves.
    b=(SAVE.parents[1]/'dimensions/minecraft/overworld/data/horizon/attachments.dat').read_bytes()
    if b.startswith(b'\x1f\x8b'):b=gzip.decompress(b)
    tag=b'\x07\x00\x0bsw_snapshot'
    while (start:=b.find(tag))>=0:
        start+=len(tag)
        size=int.from_bytes(b[start:start+4],'big')
        assert size<=65536
        yield b[start+4:start+4+size]
        b=b[start+4+size:]

def versions():
    for raw in entries():
        if raw.startswith(b'['):
            _,(serial,payload)=json.loads(raw)
            yield serial,payload,raw

def state(fresh=True):
    if fresh:run('save')
    return max(versions(),key=lambda s:s[0])[1]

def snapshot(dest):
    dest.mkdir(exist_ok=True,parents=True)
    for serial,_,raw in versions():
        (dest/('state-'+('ab'[serial%2])+'.json')).write_bytes(raw)

def info(s):
    return {k:s[k] for k in 'tier drill price drones credits taps cargo meals jobs signals lessons feeds work'.split()}

def face(yaw, pitch, wait, record):
    """Aim solely with Xbox right-stick deflection, including the 180 degree wrap."""
    for axis, goal in enumerate((yaw,pitch)):
        for _ in range(8):
            p=run('state')['player']
            error=(goal-p[('yaw','pitch')[axis]]+180)%360-180
            if abs(error)<1.65: break
            amount=.65 if abs(error)>6 else .39
            value=amount if (error>0) != (axis==1) else -amount
            duration=min(.55,max(.06,abs(error)/(54 if amount>.5 else 21)))
            x,y=(value,0) if axis==0 else (0,value)
            record('stick right',x,y,duration)
            run('pad','stick','right',x,y)
            wait(duration)
            run('pad','stick','right',0,0)
            wait(.13)
        else:
            raise RuntimeError(f'aim did not settle at {goal} from {p["yaw"],p["pitch"]}')

def dig_face(wait, action, record=lambda *v:None, mark=lambda *v:None, film=False):
    """A fresh quarry. Follow exposed ore and stop only when both costs are met."""
    assert slot()==0 and state()['pit']['away']==1
    for i,(yaw,pitch,hold) in enumerate((
        (180,5,1.65),(-166,5,.72),(-166,15,.79),(180,15,.50),
        (166,15,.80),(166,3,.76),(153,3,.62),(153,15,.83),
        (-166,-11,.79),(-153,4,.74),(-153,15,.84),(180,-11,.82),
        (166,-11,.82),(153,-11,.73),
    )):
        face(yaw,pitch,wait,record)
        if film:wait(.18)
        action('r',hold,.44 if film else .17)
        run('save')
        s=state()
        if i==0: assert run('block',0,98,-19)['block']=='minecraft:air'
        q=s['pit']
        mark('Seam'+str(i+1))
        if q['hand']>=16 and s['credits']+sum(s['cargo'])*(2**s['price'])>=22:
            return
    raise RuntimeError('Starter seam missed, '+str(info(s)))

def dock():
    """Return from space or either quarry view before a dock-only scene."""
    if state().get('space',{}).get('away'):
        trigger(False)
        time.sleep(.6)
        assert not state()['space']['away']
    if state().get('pit',{}).get('away'):
        choose(0)
        trigger(False)
        time.sleep(.54)
        run('save')
        assert not state()['pit']['away']

def acquire(thing, target, n):
    s=state()
    if thing=='cash' and s['credits']>=target:return
    choose(0)
    if thing=='cash' and s['credits']+sum(s['cargo'])*(2**s['price'])>=target:
        trigger(False)
        return
    run('pad','trigger','right',1)
    try:
        for _ in range(155):
            s=state()
            if thing=='cash' and s['credits']+sum(s['cargo'])*(2**s['price'])>=target:break
            if thing=='food' and sum(s['cargo'])>=target:break
            if thing=='job' and s['cargo'][n]>=target:break
            time.sleep(.32)
        else: raise RuntimeError(f'No progress collecting {thing} {target}')
    finally:
        run('pad','trigger','right',0)
        time.sleep(.18)
    if thing=='cash' and state()['credits']<target:
        trigger(False)
    time.sleep(.18)

def objective(s):
    t=s['tier']
    if s['drones']==0:return 4 if s['pit']['hand']>=16 else 6
    if s['drill']<3*t+1:return 2
    if not s['meals']:return 1
    if s['price']<2*t+1:return 3
    if s['drones']<t+1:return 4
    if s['drill']<3*t+3:return 2
    if s['price']<2*t+2:return 3
    if s['meals']<2+t//2:return 1
    return 8

def capture(name):
    run('screenshot',RUNTIME/(name+'.png'))

def campaign(stop, preview=False):
    run('pad','release')
    run('pad','family','xbox')
    s=state()
    if not s['drones'] and s['pit']['hand']<16:
        assert s['pit']['hand']==0,'Use a new seam or an earned factory'
        if not s['pit']['away']:
            choose(6)
            trigger()
            time.sleep(.6)
        dig_face(time.sleep,lambda button,hold,settle: trigger(True,hold))
        choose(7)
        trigger()
        time.sleep(8.)
        assert state()['work']>=1
    dock()
    stalled=0
    for phase in range(300):
        s=state();t=s['tier']
        if t>=stop:
            print('TARGET',info(s),flush=True)
            return
        wanted=objective(s)
        if phase==0 or wanted==8:
            print('PROGRESS',info(s),flush=True)
        print('  ',MAPPING[wanted],end='',flush=True)
        if wanted in (2,3,4,8):
            units={2:8+5*t,3:13+6*t,4:22+9*t,8:48+32*t+2*t*t}[wanted]
            cost=units*(1<<(s['drill']+s['price']))
            acquire('cash',cost,0)
            if state()['credits']<cost:
                print(' cash pending',flush=True)
                continue
        elif wanted==1:
            acquire('food',1<<(3*t+3),0)
        choose(wanted)
        if preview and wanted==8 and t+1==stop:
            print(' ready for next build',flush=True)
            return
        if wanted==8 and t%2==1:
            trigger()
            time.sleep(.42)
            capture('plan-'+str(t))
            trigger()
        else:
            trigger()
        time.sleep(.29)
        newer=state()
        if newer['tier']>t:
            time.sleep(1.75)
            capture('phase-'+str(t+1))
            time.sleep(10.0 if t==9 else 3.4)
            dock()
            print(' ->',newer['tier'],flush=True)
        elif newer['pit']['away']:
            dock()
        elif objective(newer)==wanted and all(s[k]==newer[k] for k in ('drill','price','drones','lessons','meals','jobs','signals')):
            stalled+=1
            print(' pending',info(newer),flush=True)
            if stalled>=3: raise RuntimeError('Repeated action did not register')
        else:
            stalled=0
            print(' ok',flush=True)
    raise RuntimeError('No ending within expected inputs')

if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument('world',type=str)
    p.add_argument('--until',type=int,choices=range(1,11),default=10)
    p.add_argument('--status',action='store_true')
    p.add_argument('--preview',action='store_true',help='stop just before purchasing the target tier')
    a=p.parse_args()
    assert a.world.isalnum()
    SAVE=HOME/'saves'/a.world/'horizon-mod-data/singularity_works'
    assert (SAVE/'island.txt').read_bytes()==b'SW-1\n'
    if a.status:
        print(info(state()))
        sys.exit()
    try:
        campaign(a.until,a.preview)
    finally:
        run('pad','release')
