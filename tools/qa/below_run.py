"""Pad-only dive tests or a normal-speed film, in a private Horizon --offscreen world.

This only reads the game's own state. All movement and decisions use the
same virtual Xbox buttons as the campaign test. Set SW_STUDIO_CUES when
building the test mod to save optional timing data for the sound mixer.
"""
from pathlib import Path
import argparse
import json
import shutil
import controller as pad
from clip import wait_step, wait_end


class Session:
    def __init__(self, world, name, film):
        assert world.isalnum() and name.isalnum()
        self.rate = 30 if film else 20
        self.name, self.frames, self.ticks = name, 0, 0
        self.commands = []
        self.cues = pad.RUNTIME / (name+'.cues')
        pad.SAVE = pad.HOME / 'saves' / world / 'horizon-mod-data/singularity_works'
        assert (pad.SAVE/'island.txt').read_bytes()==b'SW-1\n'
        pad.run('pad','release')
        pad.run('pad','family','xbox')
        self.capture = Path(pad.run('export','start',name,'--size','1920x1080' if film else '320x180',
                            '--fps',self.rate,'--frames',40000,'--hold','--format','encoder',
                            '--hud','--no-settle')['path'])
        print('start',self.capture, flush=True)
        self.wait(.20)
        self.start = self.save()['active_ticks'] - round(self.frames*20/self.rate)

    @staticmethod
    def save():
        return pad.state()

    def wait(self, seconds):
        n=max(1,round(seconds*self.rate))
        self.frames += n
        pad.run('export','step',n)
        wait_step(self.frames)

    def action(self, button, hold=.14, settle=.16):
        self.commands.append([self.frames,button])
        if button in ('lb','rb','south'):
            pad.run('pad',button,'tap')
            self.wait(hold)
        else:
            assert button in ('r','l')
            side='right' if button=='r' else 'left'
            pad.run('pad','trigger',side,1)
            self.wait(hold)
            pad.run('pad','trigger',side,0)
        if settle: self.wait(settle)

    def select(self, slot):
        cur=pad.slot()
        d=(slot-cur)%9
        for _ in range(min(d,9-d)):
            self.action('rb' if d<=4 else 'lb',.17,0)
        self.wait(.15)
        assert pad.slot()==slot,(pad.slot(),slot)

    def pos(self):
        return pad.run('state')['player']['position']

    def walk(self, horizontal=0, forward=0, duration=.5):
        self.commands.append([self.frames,'walk',horizontal,forward,duration])
        pad.run('pad','stick','left',horizontal,forward)
        self.wait(duration)
        pad.run('pad','stick','left',0,0)
        self.wait(.25)

    def describe(self, msg):
        s=pad.state()
        p=self.pos()
        trip=s.get('below',{}).get('trip') or {}
        print(self.frames,msg, [round(v,2) for v in p],
              'row/power/aim/wounds', *(trip.get(k,'-') for k in ('row','power','aim','wounds')),
              'credits',s['credits'],flush=True)

    def copy_checkpoint(self, label):
        self.save()
        assert label.isalnum()
        path=pad.RUNTIME/self.name/label
        path.mkdir(parents=True,exist_ok=True)
        pad.snapshot(path)

    def align(self, x):
        for _ in range(3):
            err=x-self.pos()[0]
            if abs(err)<.48:return
            self.walk(-1 if err>0 else 1,0,abs(err)/4.32)
        assert abs(x-self.pos()[0])<1.40,(self.pos(),x)

    def advance(self,z):
        for _ in range(3):
            d=z-self.pos()[2]
            if abs(d)<.56:break
            self.walk(0,1 if d>0 else -1,abs(d)/4.32)
        assert abs(z-self.pos()[2])<1.65,(self.pos(),z)

    def take_lift(self):
        assert pad.state()['feeds']>0
        self.select(7)
        self.action('l')
        self.action('lb')
        self.action('lb')
        self.action('r')
        self.wait(.48)
        self.action('r',.16,.82)
        assert pad.state()['below']['trip']['row']==0
        self.describe('down')
        self.wait(.98)

    def dive(self, give=True, steal=(1,), new=True, reflect=True):
        if new:self.take_lift()
        s=pad.state()
        row=s['below']['trip']['row']
        count=3+min(3,s['tier']//3)
        for i in range(row,count):
            r=pad.state()['below']['trip']
            assert r['row']==i,r
            blocked=2 if r['row']==0 else r['last']
            if blocked==r['aim']:blocked=(blocked+2)%3
            k=r['aim'] if i in steal else 3-blocked-r['aim']
            self.align(4.5-4*k)
            wave=s['tier']>=3 and i>0 and (i%2==1 or s['tier']>=8)
            if i in steal or (wave and reflect):
                delay=self.save()['below']['trip']['refresh']
                if delay:self.wait(.1+delay/20)
                self.action('r',.14,.07)
            self.advance(-16.5+6*(i+1))
            self.describe('eye' if i in steal else 'amber')
            after=pad.state()['below']['trip']
            assert after['row']==i+1,after
            if not wave or reflect:
                assert after['wounds']==r['wounds'],after
            self.wait(.82)
        self.wait(1.36)
        self.align(-3 if give else 4)
        self.advance(-16.5+6*(count+1))
        self.wait(1.24)
        assert pad.state()['below']['trip'] is not None
        self.action('r',.16,.32)
        v=pad.state()['below']
        self.describe('gave to Pip' if give else 'powered forge')
        assert v['trip'] is None
        assert v['dives']==s['below']['dives']+1 and v['given']==s['below']['given']+int(give)
        print('trade',v['hunger'],v['left'],v['mark'],v.get('swallowed',0),flush=True)

    def feed(self, catch=True):
        s=pad.state()
        if s['taps']==0:
            self.wait(1.86)
            self.action('r',4.65,.51)
        elif sum(s['cargo']) < 1 << (3*min(s['tier'],9)+3):
            self.action('r',3.85,.43)
        self.select(1)
        self.wait(.57)
        self.action('r',.14,.26)
        assert pad.state()['feeds']>s['feeds']
        self.describe('meal')
        if catch:self.catch()
        else:self.wait(5.83)

    def catch(self):
        self.wait(1.07)
        if pad.slot()!=0:self.action('l',.14,.23)
        assert pad.slot()==0
        s=pad.state()
        self.action('r',.13,.54)
        current=self.save()
        print('catch',s['bonus'],current['bonus'],flush=True)
        if current['bonus']<=s['bonus']:
            assert s['bonus']>=45 and current['credits']>s['credits']
        self.wait(1.02)

    def finish(self):
        try:
            s=self.save()
            end=s['active_ticks']
            err=end-self.start-round(self.frames*20/self.rate)
            print('total',self.frames,'frames',end-self.start,'ticks, drift',err,flush=True)
            score=next((v for v in pad.entries() if v and v[:1].isdigit()),None)
            if score:
                cues=[c for c in score.decode().splitlines() if self.start<int(c.split()[0])<=end]
                self.cues.write_text(f'{self.frames} {self.rate} {self.start}\n'+'\n'.join(cues)+'\n')
                print(len(cues),'sound cues',flush=True)
            data=dict(frames=self.frames,fps=self.rate,ticks=end-self.start,commands=self.commands,
                      below=s.get('below',{}),tier=s['tier'],taps=s['taps'],feeds=s['feeds'])
            (pad.RUNTIME/(self.name+'.json')).write_text(json.dumps(data,indent=2)+'\n')
        finally:
            pad.run('pad','release')
            if pad.run('export','status').get('active'):
                pad.run('export','stop')
                wait_end()
        print('movie',*[str(p) for p in self.capture.glob('*.mp4')],flush=True)


def run(args):
    game=Session(args.world,args.name,args.film)
    try:
        if game.save().get('space',{}).get('away') and args.scene!='idle':
            game.action('l',.14,.61)
        if game.save().get('pit',{}).get('away') and args.scene!='idle':
            game.select(0)
            game.action('l',.14,.58)
            assert not game.save()['pit']['away']
        if args.scene=='first':
            game.feed()
            game.dive()
            game.catch()
            game.wait(.77)
            game.action('l',.12,.8)
            game.select(2)
            game.wait(.60)
            game.action('r',.12,2.73)
            assert pad.state()['drill']>0
            game.action('l')
            game.wait(.96)
        elif args.scene=='archive':
            assert pad.state()['tier']==10
            for i in range(12):
                game.dive(i in (0,2,5,8,10),(1,3,5))
                game.wait(1.4)
                hist=game.save()['below']
                assert hist['depth'].bit_count()==min(i+1,11),hist
                assert hist['best']==15,hist
                if i>=8:game.copy_checkpoint('visit'+str(i+1))
                assert hist.get('core',0)==(0 if i<10 else 2 if i==10 else 1)
                print('record',i+1,hist['depth'],hist['best'],hist.get('core',0),flush=True)
        elif args.scene=='return':
            game.dive(new=False)
            game.wait(4.9)
        elif args.scene=='toll':
            old=pad.state().get('below',{}).get('swallowed',0)
            for _ in range(3):
                game.dive(True,(0,2))
                game.wait(1.73)
            game.wait(11.2)
            s=game.save()['below']
            assert s['hunger']==6 and s['swallowed']>old,s
            for _ in range(3):
                game.dive(False,())
                game.wait(.62)
            game.wait(1.8)
            s=game.save()['below']
            assert s['hunger']==3,s
            game.wait(8.)
            assert game.save()['below']['swallowed']==s['swallowed']
        elif args.scene=='deep':
            game.dive(False,(1,3,5))
            game.wait(4.63)
        elif args.scene=='pact':
            game.dive(True,(1,3,5))
            if pad.state()['below'].get('core')==2:
                game.wait(3.48)
                game.catch()
                game.wait(1.36)
            else:
                game.wait(5.87)
        elif args.scene=='idle':
            game.wait(4.2)
        elif args.scene=='meal':
            game.wait(1.44)
            game.feed(False)
            game.action('l')
            game.wait(2.74)
        elif args.scene=='branch':
            assert pad.state()['tier']==1
            game.select(8)
            game.wait(1.5)
            game.action('r',.15,2.54)
            game.action('rb',.16,.88)
            game.action('r',.15,5.97)
            assert pad.state()['tier']==2
        else: raise ValueError('unknown scene')
    finally:
        game.finish()


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('world')
    parser.add_argument('name')
    parser.add_argument('scene',choices=['first','toll','deep','pact','meal','return','branch','idle','archive'])
    parser.add_argument('--film',action='store_true')
    run(parser.parse_args())

