"""Test the complete orbit on an earned save with the built-in virtual gamepad."""
import argparse
import json
from collections import Counter
from below_run import Session
import controller as pad
from clip import wait_end

SEED=(5,224,79)
ROUTES=[0,1,2,3,1,0,2,3,2]
def volume():
    return {(x,y,z):kind.split(':')[-1].split('[')[0]
            for x,y,z,kind in pad.run("blocks",2,216,73,24,232,95)["blocks"]}

def snapshot(directory,label):
    dest=directory/label
    dest.mkdir(exist_ok=True,parents=True)
    pad.snapshot(dest)

def play(world,name,preview=False):
    game=Session(world,name,False)
    dest=pad.HOME/'test-milestones'/name
    log={'world':world,'name':name,'skies':[]}
    try:
        game.wait(2.6)
        s=game.save()
        q=s['pit']
        v=s['space']
        assert v['away']
        assert s['tier']==10
        for n in range(v['layer'],9):
            game.wait(1.28)
            v=game.save()['space']
            assert n==v['layer'] and v['haul'] is None
            cells=volume()
            assert SEED in cells and len(cells)==1025-(1<<v['round']), (n,len(cells),v['round'])
            snapshot(dest,'sky'+str(n))
            row=dict(layer=n,before=len(cells),materials=dict(Counter(cells.values())),rounds=[])
            log['skies'].append(row)
            print('sky',n,'loaded',len(cells), 'balances',v['rescues'],v['smiles'],flush=True)
            # A new map retains the previous selection. Drive one direction
            # at a time, as four actions wrap over the nine physical slots.
            lane=(2 if preview else 0) if n==0 else ROUTES[n-1]
            for _ in range((ROUTES[n]-lane)%4):
                game.action('rb',.15,.05)
            pad.run('pad','trigger','right',1)
            before=None
            for _ in range(100):
                game.wait(.99)
                v=pad.state()['space']
                assert v['layer']==n
                if v['round']==10:break
                if before!=v['round']:
                    before=v['round']
                    row['rounds'].append(before)
                    if before in [3,7,9]:
                        print(' ',before, 'doubles', flush=True)
            else:raise RuntimeError('no further launches')
            pad.run('pad','trigger','right',0)
            game.wait(.61)
            v=game.save()['space']
            assert v['round']==10 and v['layer']==n
            assert sum(a.bit_count() for a in v['taken'])==1023
            assert pad.state()['pit']==q
            remain=volume()
            assert set(remain)=={SEED},(len(remain),list(remain)[:3])
            row.update(after=len(remain),exponent=n*10+10,relics=v['relics'],smiles=v['smiles'],rescues=v['rescues'])
            snapshot(dest,'gate'+str(n))
            print('  confirmed',len(remain),'standing, 2^'+str(row['exponent']),flush=True)
            game.wait(5.05)
        v=game.save()['space']
        assert not v['outcome']
        snapshot(dest,'fork')
        game.action('r',.15,7.5)
        s=game.save()
        assert s['space']['outcome']==1
        assert not volume()
        snapshot(dest,'plant')
        game.action('r',.15,.75)
        assert set(volume())=={SEED}
        game.action('r',.15,7.6)
        s=game.save()
        v=s['space']
        assert v['outcome']==2 and v['endings']==3 and s['pit']==q and not volume()
        assert v['relics']==511
        snapshot(dest,'feed')
        log.update(final=v,edits=sum(r['before']-r['after'] for r in log['skies']), unchanged_pit=(s['pit']==q))
        game.action('l',.13,.54)
        s=game.save()
        assert not s['space']['away'] and game.pos()[1]==97
        assert not s['pit']['away']
        log['landed']=True
        print('won both',log['edits'],'removed',v['rescues'],'samples',v['smiles'],'smiles',flush=True)
    finally:
        pad.run('pad','release')
        if pad.run('export','status').get('active'):
            pad.run('export','stop')
            wait_end()
        dest.mkdir(parents=True,exist_ok=True)
        (dest/'report.json').write_text(json.dumps(log,indent=2)+'\n')

if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('world')
    ap.add_argument('name')
    ap.add_argument('--preview',action='store_true')
    args=ap.parse_args()
    play(args.world,args.name,args.preview)
