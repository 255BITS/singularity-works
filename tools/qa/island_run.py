"""Count every real block before and after automatic mining in private Horizon.

Start after returning home in a completed QA campaign. Use an offscreen client with
a private control socket. This uses a view-only camera and advances ordinary
game time at 20 ticks per output frame. No teleport, grant or world edits.
"""
from collections import Counter
from pathlib import Path
import argparse
import json
import math
import time
import controller as pad
from clip import wait_end

FIXED = {'bedrock','polished_deepslate','waxed_cut_copper','ochre_froglight','waxed_chiseled_copper'}
SHOTS = [
    (-60,141,-52, 1,92,-9),
    (-63,142,-40, 1,91,-7),
    (-57,143,-56, 1,91,-9),
    (-59,139,-48, 1,91,-9),
    (-62,136,-41, 1,92,-7),
    (-60,144,-42, 1,91,-7),
    (-62,137,-46, 1,92,-8),
    (-63,149,-40, 1,91,-7),
    (-62,146,-33, 1,92,-5),
    (-58,139,-48, 1,92,-8),
]


def aim(shot):
    x,y,z,i,j,k=shot
    yaw=math.degrees(math.atan2(x-i,k-z))
    pitch=math.degrees(math.atan2(y-j,math.hypot(x-i,z-k)))
    pad.run('camera','pose',x,y,z,yaw,pitch)


def volume():
    cells={}
    for z in (-50,-34,-18):
        rows=pad.run('blocks',-24,82,z,24,115,min(z+15,-11))['blocks']
        for x,y,d,k in rows:
            cells[x,y,d]=k.split(':')[-1].split('[')[0]
    return cells


def index(p):
    x,y,z=p
    return ((x+24)*40+z+50)*34+y-82


def missing(q):
    return {i*64+b for i,w in enumerate(q['removed']) for b in range(64) if (w>>b)&1}


def resume_ready():
    # Commands requiring the server are only issued between export steps.
    for _ in range(120):
        try:
            pad.run('save')
            return pad.state()
        except RuntimeError:
            time.sleep(.06)
    raise RuntimeError('no checkpoint')


def advance(n,previous):
    pad.run('export','step',n)
    deadline=time.monotonic()+90
    while time.monotonic()<deadline:
        d=pad.run('export','status')
        if not d.get('active'):
            raise RuntimeError('capture ended early')
        if d.get('held') and d['queued']==0 and d['frames_submitted']==previous+n:
            return previous+n
        time.sleep(.08)
    raise RuntimeError('could not advance rendering clock')


def sample(frame):
    s=resume_ready()
    q=s['pit']
    rec=dict(frame=frame,ticks=s['active_ticks'],cut=q['cut'],trips=s['work'],
             inflight=sum(len(f['loads']) for f in q['fleet']),
             active=sum(f['stage']!=0 for f in q['fleet']),
             gems=q['gems'],stolen=s.get('below',{}).get('swallowed',0))
    assert rec['cut']+q['hand']==sum(w.bit_count() for w in q['removed'])
    assert not q['paused'] and q['marker'] is None and not q['away']
    print('frame',frame,'cut',q['cut'],'trips',s['work'],'active',rec['active'],flush=True)
    return rec,s


def verify_reopened(name):
    # Repeat after a full quit. A persisted mask must describe actual air,
    # and only a dock strike should change ore in an exhausted world.
    data=json.loads((pad.RUNTIME/(name+'-counts.json')).read_text())
    cells=volume()
    start=resume_ready()
    q=start['pit']
    facts=dict(blocks=len(cells),cut=q['cut'],trips=start['work'],gems=q['gems'],
               remaining=sum(b not in FIXED for b in cells.values()))
    assert len(cells)==data['after']
    assert facts['cut']==data['target']==len(missing(q))-q['hand']
    assert q['hand']==data.get('hand',0)
    assert facts['remaining']==data['roofed']
    assert facts['trips']==data['events'][-1]['trips'] and facts['gems']==8
    assert all(f['stage']==0 and not f['loads'] for f in q['fleet'])
    assert not ({index(p) for p in cells}&missing(q))
    pad.choose(0)
    pad.run('look',0,15)
    time.sleep(.42)
    facts.update(strikes_prior=start['taps'],ore_prior=sum(start['cargo']))
    pad.trigger(True,1.15)
    time.sleep(.35)
    after=resume_ready()
    facts.update(strikes_after=after['taps'],ore_after=sum(after['cargo']))
    assert facts['strikes_after']>facts['strikes_prior']
    assert facts['ore_after']>facts['ore_prior']
    assert after['work']==facts['trips'] and after['pit']['cut']==facts['cut']
    print('Reopened',facts)
    (pad.RUNTIME/(name+'-reopen.json')).write_text(json.dumps(facts,indent=2)+'\n')


def run(args):
    assert args.world.isalnum() and args.name.isalnum()
    pad.SAVE=pad.HOME/'saves'/args.world/'horizon-mod-data/singularity_works'
    assert (pad.SAVE/'island.txt').read_bytes()==b'SW-1\n'
    pad.run('pad','family','xbox')
    pad.run('pad','release')
    if args.resume:
        return verify_reopened(args.name)
    first=resume_ready()
    assert first['drones']==10
    pad.dock()
    aim(SHOTS[args.shot])
    pad.run('export','start',args.name,'--size','1920x1480',
            '--fps',1,'--frames',6500,'--hold','--format','encoder','--no-settle')
    try:
        frame=0
        if args.scout:
            for shot in SHOTS:
                aim(shot)
                frame=advance(3,frame)
            return
        start,s=sample(frame)
        events=[start]
        field=volume()
        assert not s['pit']['builds']
        prior=missing(s['pit'])
        assert not prior.intersection(map(index,field)),'prior excavation differs from the visible terrain'
        hand=s['pit']['hand']
        # Highest fixed block in each column hides the remainder from a drone.
        roof={}
        for (x,y,z),block in field.items():
            if block in FIXED:roof[x,z]=max(roof.get((x,z),0),y)
        expected={p for p in field if p[1]>roof.get((p[0],p[2]),0)}
        assert len(expected)+len(prior)==17022,(len(expected),len(prior))
        target=start['cut']+len(expected)
        removed=Counter(field[p] for p in expected)
        untouched={p:block for p,block in field.items() if p not in expected}
        result=dict(before=len(field),target=target,hand=hand,added=len(expected),by_kind=dict(sorted(removed.items())),
                    roofed=sum(b not in FIXED for b in untouched.values()),
                    expected_after=len(untouched),camera=SHOTS[args.shot],events=events)
        dest=pad.RUNTIME/(args.name+'-counts.json')
        next_check=270
        pending=None
        while frame<6200:
            step=1 if pending else 10 if events[-1]['cut']<target-300 else 3
            frame=advance(step,frame)
            rec,s=sample(frame)
            events.append(rec)
            assert abs(rec['ticks']-start['ticks']-20*frame)<=1
            assert rec['cut']>=events[-2]['cut']
            if frame>=next_check or pending or rec['cut']==target:
                if frame>=next_check:next_check+=270
                current=volume()
                changed=[(p,field.get(p),b) for p,b in current.items() if field.get(p)!=b]
                assert not changed,changed[:10]
                assert set(untouched).issubset(current)
                gone=set(field)-set(current)
                assert gone.issubset(expected)
                # blocks() sees the rendered client's chunks. A held export
                # may still have a delivery of block changes from the last
                # integrated-server tick pending. Each pending cell must
                # already be aboard a real craft and gone by the next frame.
                observed={index(p) for p in gone}
                saved=missing(s['pit'])-prior
                assert observed<=saved,(len(observed),len(saved),list(observed-saved)[:5])
                if pending:
                    assert pending<=observed,sorted(pending-observed)
                    rec['caught_up']=len(pending)
                pending=saved-observed
                if pending:
                    manifest={i for f in s['pit']['fleet'] for i in f['loads']}
                    print('In transit',sorted(pending),'onboard',sorted(pending & manifest),flush=True)
                    assert pending<=manifest and len(pending)<=10, sorted(pending-manifest)
                    rec['pending']=sorted(pending)
                else:
                    assert len(gone)==rec['cut']-start['cut']
                rec['solids']=len(current)
                dest.write_text(json.dumps(result,indent=2)+'\n')
            if rec['cut']==target and rec['active']==0:
                assert current==untouched and rec['gems']==8
                break
            if len(events)>6 and rec['cut']<target:
                assert events[-6]['cut']<rec['cut'], 'fleet stalled'
        else:
            raise RuntimeError('island did not empty')
        frame=advance(30,frame)
        rec,final=sample(frame)
        assert all(final[k]==s[k] for k in ('work','credits','cargo','pit','sold'))
        assert volume()==untouched
        result.update(after=len(untouched),depleted_at=events[-1]['frame'],
                      stable_for=30,total=frame,deliveries=rec['trips']-start['trips'],
                      stolen=rec['stolen']-start['stolen'])
        events.append(rec)
        dest.write_text(json.dumps(result,indent=2)+'\n')
        print('FINISHED',len(expected),'removed,',len(untouched),'left,',frame,'frames',flush=True)
    finally:
        if pad.run('export','status').get('active'):
            pad.run('export','stop')
            wait_end()
        pad.run('camera','off')


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('world')
    parser.add_argument('name')
    parser.add_argument('--shot',type=int,default=0,choices=range(len(SHOTS)))
    parser.add_argument('--scout',action='store_true')
    parser.add_argument('--resume',action='store_true',help='verify the exhausted save on the next launch')
    run(parser.parse_args())
