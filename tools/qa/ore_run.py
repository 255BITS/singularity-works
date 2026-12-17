"""Integrated playtest or capture in a marked QA world on the private socket.

Uses the gamepad for all decisions, mining and travel. The test operator
sets the camera heading for repeatable crosshair work. The only block
operations in this test are reads of the game's authoritative world.
"""
import argparse
import json
from collections import Counter
import controller as pad
from below_run import Session


def block(x, y, z):
    b = pad.run('block', x, y, z)
    assert b['loaded'], b
    return b['block'].split(':')[-1]


def patch():
    a = pad.run('blocks', -2, 82, -21, 2, 115, -17)['blocks']
    return {(x,y,z):k.split(':')[-1] for x,y,z,k in a}

def face_blocks():
    return {(x,y,z):k for x,y,z,k in pad.run('blocks',-6,94,-22,6,103,-15)['blocks']}


class Test(Session):
    def look(self, yaw, pitch, settle=.24):
        self.commands.append([self.frames,'look',yaw,pitch])
        pad.run('look',yaw,pitch)
        self.wait(settle)

    def check(self, name):
        s=self.save()
        q=s['pit']
        row=dict(label=name,frame=self.frames,tick=s['active_ticks'],trips=s['work'],cash=s['credits'],
                 bag=s['cargo'],stock=q['stock'],cut=q['cut'],hand=q['hand'],place=q['away'],
                 built=len(q['builds']),marked=q['marker'],paused=q['paused'],
                 active=sum(f['stage']!=0 for f in q['fleet']),
                 flying=sum(len(f['loads']) for f in q['fleet']))
        self.marks.append(row)
        print(self.frames,name,'cut',q['cut'],'by hand',q['hand'],'trips',s['work'],
              'carrying',row['flying'],'stock',q['stock'],flush=True)
        return row

    def pitch(self,goal):
        # Only the right stick changes the viewing angle in the cave run.
        for _ in range(7):
            p=pad.run('state')['player']['pitch']
            d=goal-p
            if abs(d)<1.8:return
            amount=.65 if abs(d)>5 else .39
            stick=amount if d<0 else -amount
            seconds=min(.37,max(.065,abs(d)/(54 if amount>.5 else 21)))
            self.commands.append([self.frames,'stick right',0,stick,seconds])
            pad.run('pad','stick','right',0,stick)
            self.wait(seconds)
            pad.run('pad','stick','right',0,0)
            self.wait(.12)
        print('target pitch',goal,'actual',pad.run('state')['player']['pitch'],flush=True)

    def cave(self):
        assert self.check('Entrance')['place']==1
        self.wait(.64)
        self.action('r',.52,.38)
        assert block(0,98,-19)=='air'
        self.walk(forward=1,duration=.50)
        self.walk(horizontal=-1,duration=1.14)
        self.pitch(11)
        self.wait(.40)
        self.walk(forward=1,duration=1.82)
        self.wait(.82)
        print('inside',self.pos(),pad.run('state')['player']['pitch'],flush=True)
        assert 89.9<=self.pos()[1]<91. and -5<self.pos()[0]<-4
        assert block(-5,91,-28)=='shroomlight'
        self.action('r',.36,.44)
        assert block(-5,91,-28)=='air'
        self.pitch(24)
        self.wait(.44)
        self.action('r',.695,.44)
        assert block(-5,89,-29)=='air'
        m=self.check('Prism')
        assert m['bag']==[4,0,0,16],m
        self.select(8)
        self.wait(.94)
        self.action('r',.15,.76)
        assert self.check('Cave sale')['cash']==20
        self.action('l')
        self.action('l',.15,.41)
        self.select(2)
        self.action('r',.16,1.8)
        assert self.save()['drill']==1
        self.action('l')
        self.action('r',.16,1.45)
        self.check('First drill')

    def lamp(self, fast):
        self.select(0)
        self.look(164,2)
        assert block(-1,98,-19)=='coal_ore'
        stock=pad.state()['pit']['stock'][2]
        self.action('r',.18 if fast else .34,.38)
        assert block(-1,98,-19)=='air'
        assert self.check('Lamp material')['stock'][2]==stock+3
        self.select(3)
        self.wait(.36)
        self.action('r',.15,.47)
        assert block(-1,98,-19)=='sea_lantern'
        assert self.check('Lamp placed')['stock'][2]==stock+2
        self.action('l',.13,.24)
        assert pad.slot()==0

    def opening(self):
        first=self.check('At the seam')
        assert first['place']==1 and first['hand']==0
        assert [block(0,98,z) for z in (-19,-20,-21)]==['copper_ore','copper_ore','nether_quartz_ore']
        self.wait(1.24)
        if self.rate==20:
            self.select(7)
            self.action('r')
            assert self.save()['drones']==0
            self.action('l')
        before=face_blocks()
        pad.dig_face(self.wait,self.action,lambda *a:self.commands.append([self.frames,*a]),
                     self.check,self.rate==30)
        s=self.save()
        after=face_blocks()
        hand=s['pit']['hand']
        assert len(set(before)-set(after))==hand,(len(before),len(after),hand)
        assert all(before.get(p)==k for p,k in after.items())
        assert s['pit']['cut']==0 and s['work']==0 and s['taps']>0
        self.copy_checkpoint('plans')
        self.wait(.92)
        self.select(7)
        self.wait(.92)
        self.action('r',.15,.8)
        built=self.check('First flight')
        assert built['place']==2 and built['trips']==0 and self.save()['drones']==1
        assert sum(built['bag'])==sum(s['cargo'])-22 and built['cash']==0
        self.wait(2.8)
        flight=self.check('First cut')
        assert flight['flying']==flight['cut'] and flight['cut']>0
        assert flight['bag']==built['bag'] and flight['cash']==0
        self.wait(4.16)
        first=self.check('Unload')
        assert first['cut']==4 and first['trips']==1
        assert sum(first['bag'])+first['cash']>sum(built['bag'])
        self.wait(1.45)
        self.action('l',.14,.64)
        assert pad.slot()==7
        self.action('r',.14,.75)
        # A first-rank rotor, crusher and steward, bought with earned chips.
        for i in range(3):
            if i:self.action('rb',.15,.48)
            self.action('r',.15,.80)
        self.action('l',.14,.63)
        assert self.save()['rig']['levels']==[0,1,1,1]
        self.select(0)
        self.wait(5.4)
        s=self.save()
        assert s['feeds']>0 and s['work']>=2 and s['pit']['hand']==hand
        self.check('Automatic feeding')
        self.copy_checkpoint('online')
        self.summary=dict(hand=hand,minerals=s['taps'],start_ore=sum(built['bag']),cost=22,
                          first_ore=sum(first['bag'])-sum(built['bag']),first_paid=first['cash'],
                          feeds=s['feeds'],trips=s['work'],rig=s['rig'])
        print('AUTOMATED',self.summary,flush=True)
        self.wait(1.)

    def samples(self):
        """Meet the hand requirement, track both crystals, earn a larger hold."""
        from math import atan2, degrees, hypot
        def aim(yaw,pitch):
            pad.face(yaw,pitch,self.wait,lambda *a:self.commands.append([self.frames,*a]))
            self.wait(.30)
        def face(p):
            x,y,z=self.pos()
            a,b,c=(p[0]+.5-x,p[1]+.5-y-1.62,p[2]+.5-z)
            aim(degrees(atan2(-a,c)),degrees(atan2(-b,hypot(a,c))))
            print('looking',self.pos(),pad.run('looking-at'),flush=True)
        def track():
            self.select(5)
            self.action('r',.15,1.10)
            self.action('l',.15,.36)
        assert self.check('Begin')['hand']==0
        self.wait(1.)
        pad.dig_face(self.wait,self.action,lambda *a:self.commands.append([self.frames,*a]),
                     self.check,self.rate==30)
        assert self.save()['pit']['samples']==3
        track()
        aim(180,6)
        self.walk(forward=1,duration=.50)
        face((-3,98,-21))
        self.action('r',.91,.35)
        assert self.save()['pit']['samples']==7,self.save()['pit']['samples']
        self.check('Amethyst')
        track()
        aim(180,11)
        self.walk(horizontal=-1,duration=1.14)
        self.walk(forward=1,duration=1.82)
        self.wait(.82)
        print('bottom',self.pos(),flush=True)
        face((-5,91,-28))
        self.action('r',.32,.44)
        assert block(-5,91,-28)=='air'
        face((-5,89,-29))
        self.action('r',.65,1.1)
        assert block(-5,89,-29)=='air'
        assert self.save()['pit']['samples']==15
        self.check('Complete')
        self.select(7)
        self.wait(1.)
        self.action('r',.15,7.45)
        full=self.check('Full')
        assert full['cut']==full['flying']==8 and not full['trips']
        self.wait(2.52)
        landed=self.check('Unloaded')
        assert landed['cut']==8 and landed['trips']==1
        assert self.save()['pit']['samples']==15
        self.summary=dict(samples=4,hold=full['flying'],hand=full['hand'],
                          unloaded=landed['trips'],proceeds=landed['cash']-full['cash'])
        self.wait(.8)

    def fleet(self):
        assert self.save()['drones']==10
        self.select(7)
        if not self.save()['pit']['paused']:
            self.action('r')
        self.wait(4.6)
        self.lamp(True)
        self.look(180,4)
        self.select(6)
        self.wait(.57)
        before=patch()
        start=self.check('Mark original face')
        assert start['paused'] and start['active']==0
        self.action('r',.13,.42)
        assert self.save()['pit']['marker']==[0,-19]
        self.action('l')
        self.action('l')
        self.select(4)
        self.action('l')
        assert self.check('Overhead')['place']==2
        for i in range(32):
            self.wait(3.4)
            sample=self.check('Watch')
            if i==1:
                self.action('rb',.15,1.3)
                self.action('rb',.15,3.15)
                self.action('rb')
            if sample['cut']>start['cut'] and sample['active']==0:
                self.wait(1.5)
                if self.check('Wait')['active']==0:break
        else: raise AssertionError('Fleet failed to finish strip')
        self.wait(1.25)
        settled=self.check('Exhausted')
        after=patch()
        gone=set(before)-set(after)
        assert len(gone)==settled['cut']-start['cut']
        assert set(after).issubset(before)
        assert all(after[p]==before[p] for p in after)
        assert all(after[x,82,z]=='bedrock' for x in range(-2,3) for z in range(-21,-16))
        assert after[-1,98,-19]=='sea_lantern'
        assert all(y==82 or (x==-1 and z==-19 and y<=98) for x,y,z in after)
        assert all(p in after for p in before if p[0]==-1 and p[2]==-19 and p[1]<=98)
        self.wait(8.2)
        quiet=self.check('No new income')
        for key in ['cash','bag','stock','cut','trips']:
            assert quiet[key]==settled[key],key
        self.summary=dict(before=len(before),after=len(after),changed=len(gone),
                          removed=dict(Counter(before[p] for p in gone)),
                          bedrock=25,protected_column=sum(p[1]>82 for p in after))
        print('STRIP',self.summary,flush=True)
        self.action('lb',.15,1.6)
        self.action('l')
        self.select(1)
        self.action('r',.15,4.2)
        self.check('Hungry')

    def report(self):
        data={'events':self.marks,'result':self.summary}
        (pad.RUNTIME/(self.name+'-blocks.json')).write_text(json.dumps(data,indent=2)+'\n')


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('world')
    parser.add_argument('name')
    parser.add_argument('scene',choices=['opening','fleet','cave','samples'])
    parser.add_argument('--film',action='store_true')
    args=parser.parse_args()
    g=Test(args.world,args.name,args.film)
    g.marks=[]
    g.summary={}
    try:
        getattr(g,args.scene)()
    finally:
        g.report()
        g.finish()
