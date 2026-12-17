"""Native survival and orbit integration checks for a disposable QA world.

The test reads checkpoints and world blocks. Movement, digging, placement,
gifts, purchases and the final decision use Horizon's virtual gamepad. The
camera can optionally use repeatable headings rather than a stick.
"""
import sys, json, math, time, argparse
from pathlib import Path
import controller as pad
from clip import wait_step,wait_end
from below_run import Session


def read(world,save=True):
    pad.SAVE=pad.HOME/'saves'/world/'horizon-mod-data/singularity_works'
    assert (pad.SAVE/'island.txt').read_bytes()==b'SW-2\n'
    if save: pad.run('save')
    pages=[]
    entries=list(pad.entries())
    for raw in entries:
        if raw[:1] in (b'A',b'B'):
            extra=next((p for p in entries if p[:1]==raw[:1].lower()),None)
            if extra is None:continue
            raw=raw[1:]+extra[1:]
        if raw.startswith(b'['):
            checksum,(n,s,h)=json.loads(raw)
            h.setdefault('bored',0)
            h.setdefault('drilled',0)
            if s['pit']['fleet'] and isinstance(s['pit']['fleet'][0],list):
                def cell(i):
                    return [i//34//40-24,i%34+82,i//34%40-50] if i<66640 else [0,0,0]
                s['pit']['fleet']=[dict(stage=k,at=cell(a),origin=cell(b),ticks=t,length=l,mode=m,loads=u)
                    for k,a,b,t,l,m,u in s['pit']['fleet']]
            pages.append((n,s,h))
    return max(pages,key=lambda row:row[0])


def show(world):
    n,s,h=read(world)
    pit=s['pit']
    print('checkpoint',n,'hand',pit.get('hand',0),'tier',s['tier'],'drones',s['drones'],'cuts',pit.get('cut',0),'returns',s.get('work',0))
    print('feeding',{k:v for k,v in h.items() if k not in ('buffer','walls','shore')},'flight',len(h['buffer']))
    pl=pad.run('state')['player']
    print('pose',pl['position'],pl['yaw'],pl['pitch'])


def inventory():
    return {k.split(':')[-1]:v for k,v in pad.run('inventory')['counts'].items()}


def block(x,y,z):
    b=pad.run('block',x,y,z)
    assert b['loaded'],b
    return b['block'].split(':')[-1].split('[')[0]


class Cove(Session):
    def __init__(self,world,name,film=False,stick=False,attach=False):
        assert world.isalnum() and name.isalnum()
        self.rate=30 if film else 20
        self.world,self.stick,self.name=world,stick,name
        self.commands,self.marks=[],[]
        self.frames=0
        self.cues=pad.RUNTIME/(name+'.cues')
        read(world,False) if attach else None
        if attach:
            status=pad.run('export','status')
            assert status.get('active')
            self.frames=status['frames_submitted']
            self.capture=Path(status.get('path','unavailable'))
        else:
            pad.run('pad','release')
            pad.run('pad','family','xbox')
            size='1920x1080' if film else '320x180'
            self.capture=Path(pad.run('export','start',name,'--size',size,'--fps',self.rate,
                              '--frames',48000,'--hold','--format','encoder','--hud','--no-settle')['path'])
            self.wait(.23)
        self.start=self.save()['active_ticks']-round(self.frames*20/self.rate)
        print('capture',self.capture,flush=True)
    def save(self):
        return read(self.world)[1]
    def state(self):
        return read(self.world)[1:]
    def mark(self,label,verbose=True):
        s,h=self.state()
        p=s['pit']
        bag=inventory()
        mass=h['swallowed']+h['pleased']+1
        level=mass.bit_length()-1
        world=h.get('garden',{})
        spent=sum([2048,8192,16384][:world.get('rank',0)])
        assert h['credits']+spent==2**level-2**h['bought']
        assert s['credits']==0 and s['feeds']==h['swallowed']
        pending=[i for t,first,ids in world.get('stream',[]) for i in ids]
        assert len(pending)==len(set(pending))==world.get('cut',0)-world.get('eaten',0)
        assert sum(x.bit_count() for x in world.get('gone',[]))==world.get('cut',0)
        assert all(world['gone'][i//64] & 1<<(i%64) for i in pending)
        assert h['launched']==h['swallowed']+len(h['buffer'])+len(pending)
        assert h['swallowed']==sum(h[k] for k in ('gifts','pulled','loose','mined','torn','drilled'))+world.get('eaten',0)
        assert h['bored']==h['drilled']+sum(b['source']=='Drill' for b in h['buffer'])
        carried=sum(len(v['loads']) for v in p['fleet'])
        assert p['cut']==h['mined']+carried+sum(b['source']=='Drone' for b in h['buffer'])
        assert h['gnaw']==h['torn']+sum(b['source']=='Wild' for b in h['buffer'])
        assert sum(int(v).bit_count() for v in (h['shore']+p['removed']))==p['cut']+h['gnaw']+p['hand']+h['bored']
        row=dict(label=label,frame=self.frames,tick=s['active_ticks'],position=self.pos(),
                 mass=mass,level=level,inventory=bag,hand=p['hand'],cut=p['cut'],drones=s['drones'],bored=h['bored'],drilled=h['drilled'],
                 carried=carried,trips=s['work'],flight=len(h['buffer']),sky=s.get('space',{}).get('layer',0),
                 **{k:h[k] for k in ('wish','credits','swallowed','bought','gifts','pulled','loose','mined','torn','pleased')})
        if world:
            row['garden']={k:v for k,v in world.items() if k not in ('stream','gone')}
            row['garden']['cargo']=len(pending)
            row['garden']['fleet']=128<<world['rank']
            print(self.frames,label,'planet',row['garden'],flush=True)
        self.marks.append(row)
        if verbose:
            print(self.frames,label,'mass',mass,'hand',p['hand'],'flight',len(h['buffer']),
                  'tech',h['bought'],'cuts',p['cut'],'inventory',bag,flush=True)
        return row
    def look(self,yaw,pitch,delay=.17):
        if self.stick:
            pad.face(yaw,pitch,self.wait,lambda *args:self.commands.append([self.frames,*args]))
        else:
            self.commands.append([self.frames,'look',yaw,pitch])
            pad.run('look',yaw,pitch)
        self.wait(delay)
    def aim(self,at):
        x,y,z=self.pos()
        dx,dy,dz=at[0]+.5-x,at[1]+.5-y-1.62,at[2]+.5-z
        self.look(math.degrees(math.atan2(-dx,dz)),math.degrees(math.atan2(-dy,math.hypot(dx,dz))))
    def finish(self):
        try:
            self.mark('End of session')
            (pad.RUNTIME/(self.name+'.marks.json')).write_text(json.dumps(self.marks,indent=2)+'\n')
        finally:
            super().finish()

    def mine(self):
        start=self.mark('Spawn')
        assert start['hand']==start['credits']==0 and start['mass']==1
        assert block(0,98,-12)=='copper_ore' and block(0,98,-11)=='copper_ore'
        self.wait(.5)
        self.action('r',1.69,.37)
        assert block(0,98,-12)==block(0,98,-11)=='air'
        self.mark('Released drops')
        self.walk(forward=1,duration=.80)
        self.action('r',1.08,.24)
        if block(0,98,-10)!='air':
            self.aim([0,98,-10])
            self.action('r',1.12,.18)
        self.look(0,61)
        self.action('r',.74,.18)
        self.look(0,12)
        self.walk(forward=1,duration=.55)
        self.look(0,57)
        self.action('r',.81,.21)
        self.look(0,39)
        self.action('r',.82,.26)
        self.look(0,5)
        self.walk(forward=1,duration=.30)
        if block(0,98,-10)!='air':self.action('r',1.03,.62)
        for z in range(-12,-9):
            for y in [98,97]:
                pos=[0,y,z]
                if block(*pos)!='air':
                    self.aim(pos)
                    self.action('r',1.09,.38)
        self.look(0,4)
        if inventory().get('nether_quartz_ore',0)<2:
            self.walk(forward=1,duration=.14)
            self.walk(forward=-1,duration=.16)
        row=self.mark('Picked up')
        assert row['hand']>=6 and row['credits']==0 and row['mass']==1,row
        # A drop can jump sideways and get picked up on the way to Pip.
        assert row['inventory'].get('copper_ore',0)>=2 and row['inventory'].get('nether_quartz_ore',0)>=1,row
        self.align(-3.5)
        self.look(0,2.8)
        self.wait(.56)
        ready=self.mark('By the nest')
        assert ready['inventory'].get('copper_ore',0)>=2 and ready['inventory'].get('nether_quartz_ore',0)>=1
        print('by nest',self.pos(),flush=True)
    def offer(self):
        before=self.mark('Inventory before first gift')
        self.action('l',.17,.42)
        out=self.mark('One block leaves the stack')
        assert out['flight']==1 and out['mass']==1 and out['credits']==0
        assert out['inventory']['copper_ore']==before['inventory']['copper_ore']-1
        self.wait(2.05)
        paid=self.mark('First swallow')
        assert paid['mass']==3 and paid['credits']==1
        self.action('r',.15,.52)
        assert self.mark('Buy pick')['bought']==1
        self.action('l',3.02,.16)
        two=self.mark('Held LT')
        assert two['gifts']==2 and two['mass']==5 and two['wish']==1
        self.action('r',.14,.48)
        assert self.mark('Buy magnet')['bought']==2
        self.action('l',.15,2.12)
        assert self.mark('Third offer')['gifts']==3
        self.action('l',.14,2.26)
        assert self.mark('Fourth offer')['gifts']==4
        self.wait(3.63)
        fifth=self.mark('Hands off')
        assert fifth['pulled']>=1 and fifth['gifts']==4
        self.wait(2.35)
        assert self.mark('Last stray block')['pulled']>=2


    def drone(self):
        # Step away from the nest to survey the face. The native hotbar and
        # ordinary mining controls must be available again without a menu.
        self.look(-89,3)
        self.walk(forward=1,duration=.74)
        self.mark('Back at the outcrop')
        for p in [[1,98,-11],[1,98,-12],[1,98,-10],[1,97,-11],[1,97,-12],[1,97,-10],[1,99,-11],[1,99,-10],[2,98,-11],[2,98,-12],[2,99,-12],[2,99,-11],[2,98,-10],[2,97,-11],[2,97,-10],[2,97,-12]]:
            if block(*p)=='air':continue
            self.aim(p)
            self.action('r',.59,.18)
            if self.save()['pit']['hand']>=16:break
        self.wait(.62)
        assert self.mark('The sixteenth block')['hand']>=16
        self.look(0,2.4)
        self.align(-3.5)
        self.wait(.72)
        self.action('r',.17,.21)
        row=self.mark('Buy drone')
        assert row['drones']==1 and row['cut']==0
        first=self.save()['pit']['fleet'][0]
        assert first['stage']==1
        p=first['at']
        tile=block(*p)
        print('drone target',p,tile,flush=True)
        assert tile!='air'
        self.wait(.18 if self.stick else .37)
        launched=self.frames
        self.aim(p)
        self.wait(max(.12,first.get('length',32)/20+.90-(self.frames-launched)/self.rate))
        row=self.mark('Removed by drone')
        assert row['cut']>=1 and block(*p)=='air' and (row['mined']==0 or self.stick)
        self.wait(1.13)
        self.look(0,-2)
        self.wait(4.9)
        assert self.mark('First rack swallowed')['mined']>=4

    def upgrades(self):
        self.look(0,1)
        for i in range(110):
            s,h=self.state()
            if h['bought']==10:break
            if h['credits']>=1<<h['bought']:
                self.action('r',.17,.38)
                row=self.mark('Upgrade')
                assert row['bought']==h['bought']+1
            else:
                self.wait(2.30)
                if i%8==0:self.mark("Progress")
        else:raise RuntimeError("timed out")
        s,h=self.state()
        assert s['drones']==128 and h['mined']>0 and h['torn']>0
        self.mark('World Eater')

    def launch(self):
        """Take the island route. Boarding the bridge is voluntary."""
        self.look(0,1)
        for i in range(90):
            s,h=self.state()
            if s.get('space',{}).get('away'):return
            if h['swallowed']+h['pleased']+1>=16384 or i%5==0:
                self.action('r',.15,.86)
                if self.save().get('space',{}).get('away'):
                    self.mark('Sky bridge')
                    return
            self.wait(5.)
        raise AssertionError('Sky bridge did not open')

    def orbit(self,until=9,lane=0):
        seen=set()
        records=[]
        choices=[0,1,2,3,1,0,2,3,2]
        last=-1
        for i in range(290):
            s,h=self.state()
            v=s['space']
            z=v['layer']
            n=v['round']
            assert v['away'] and s['credits']==0
            assert sum(v['choices'])==z*10+n
            haul=v.get('haul') or {}
            removed=2**n-1+haul.get('cut',0)
            assert sum(x.bit_count() for x in v['taken'])==removed
            assert z*10+n>=last
            last=z*10+n
            if z not in seen:
                # The save can switch layers one tick before Horizon
                # sends the new chunks. Advance the held simulation and
                # re-read both sides before inspecting a fresh sky.
                if n==0 and not removed:
                    self.wait(.32)
                    v=self.save()['space']
                    assert v['layer']==z
                    n=v['round']
                    haul=v.get('haul') or {}
                    removed=2**n-1+haul.get('cut',0)
                    assert sum(x.bit_count() for x in v['taken'])==removed
                tiles=pad.run("blocks",2,216,73,24,232,95)["blocks"]
                print(self.frames,'sky',z,'round',n,'terrain',len(tiles),'taken',removed,flush=True)
                # The query sees the client replica, occasionally a tick
                # behind the server when a cut has just taken place.
                assert abs(len(tiles)+removed-1024)<=24
                seen.add(z)
                for _ in range((choices[z]-lane)%4):
                    self.action('rb',.14,.06)
                lane=choices[z]
                records.append(dict(sky=z,frame=self.frames,blocks=len(tiles),removed=removed))
                self.mark('Sky '+str(z),False)
            if z>=until:
                break
            if z==8 and n==10:
                self.wait(5.5)
                break
            if haul.get('phase')==2 and .22<haul.get('tick',0)/19.<.76:
                self.action('r',.14,.42)
            self.wait(2.83 if n<10 else 1.65)
        else:raise RuntimeError('orbit did not advance')
        (pad.RUNTIME/(self.name+'.skies.json')).write_text(json.dumps(records,indent=2)+'\n')
        if until==9:
            v=self.save()['space']
            print('ending',v['choices'],v['links'],v['rescues'],v['smiles'],v['relics'],flush=True)
            assert v['layer']==8 and v['round']==10 and sum(v['choices'])==90
            assert bool(v['relics'])
            self.action('r',.17,7.36)
            assert self.save()['space']['outcome']==1
            self.mark('Plant it')
            self.action('r',.17,.97)
            assert self.save()['space']['outcome']==0
            self.action('r',.17,7.26)
            assert self.save()['space']['outcome']==2
            self.mark('Feed it')
            self.action('l',.17,1.67)
            v=self.save()['space']
            assert not v['away'] and v['endings']==3
            self.mark('Back at the nest')


def main(args):
    if args.scene=='inspect':
        show(args.world)
        return
    session=Cove(args.world,args.name,args.film,args.stick)
    try:
        if args.scene in ('opening','full','quarry','meals'):
            session.mine()
        if args.scene in ('full','quarry','meals','feeding'):
            session.offer()
        if args.scene in ('full','quarry','fleet'):
            session.drone()
        if args.scene in ('full','depart'):
            session.upgrades()
            session.launch()
        if args.scene in ('full','orbit'):
            session.orbit()
        if args.scene=='crossing':
            session.mark('Restored in belt')
            session.orbit(until=8)
            session.mark('Entering Everything')
        if args.scene=='idle':
            session.wait(args.seconds)
    finally:
        session.finish()


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('world')
    parser.add_argument('name',nargs='?',default='HungerTest')
    parser.add_argument('scene',nargs='?',default='inspect',choices=['inspect','opening','feeding',
                        'meals','quarry','fleet','depart','orbit','crossing','full','idle'])
    parser.add_argument('--film',action='store_true')
    parser.add_argument('--stick',action='store_true')
    parser.add_argument('--seconds',type=float,default=5.)
    main(parser.parse_args())
