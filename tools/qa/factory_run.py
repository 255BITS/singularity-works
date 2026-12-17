"""From the starter seam to both endings on one unedited controller save.

After the first drone, never press Mine, Feed, Ship or Sell again. Everything
the player buys is funded by actual block deliveries and production bonuses.
"""
import argparse
import json
import controller as pad
from ore_run import Test
from orbit_run import volume, ROUTES, SEED


def chips(s):
    return (s['pit']['hand']//4).bit_length()+s['work'].bit_length()-s['rig'].get('packs',0)-sum(
        (1<<v)-1 for v in s['rig']['levels'])


class Factory(Test):
    def record(self, label):
        s=self.save()
        v=s.get('space',{})
        row=dict(label=label,frame=self.frames,tick=s['active_ticks'],tier=s['tier'],
            drill=s['drill'],price=s['price'],drones=s['drones'],credits=s['credits'],
            meals=s['meals'],feeds=s['feeds'],orders=s['shipments'],taps=s['taps'],
            chips=chips(s),rig=s['rig']['levels'],hand=s['pit']['hand'],cut=s['pit']['cut'],
            trips=s['work'],sky=v.get('layer'),round=v.get('round'))
        self.log['events'].append(row)
        print(self.frames,label,'tier',s['tier'],'drill',s['drill'],'drones',s['drones'],
            'trips',s['work'],'cut',row['cut'],'meals',s['meals'],'chips',row['chips'],flush=True)
        assert row['hand']==self.log['hand'] and row['taps']==self.log['taps']
        assert s['scans']==s['total_misses']==s['lessons']==s.get('below',{}).get('dives',0)==0
        assert not s['surveying']
        return s

    def snap(self,label):
        self.save()
        pad.snapshot(self.dest/label)

    def sky(self,n,previous=0):
        self.wait(1.45)
        s=self.record('orbit'+str(n))
        q=s['pit']
        v=s['space']
        assert v['away'] and v['layer']==n and v['round']==0 and s['drones']==s['tier']
        cells=volume()
        assert len(cells)==1024 and SEED in cells,(n,len(cells))
        self.snap('sky'+str(n))
        lane=ROUTES[n]
        for _ in range((lane-previous)%4):
            self.action('rb',.13,.08)
        pad.run('pad','trigger','right',1)
        try:
            sequence=[]
            for j in range(45):
                self.wait(1.73 if v['round']<9 else .79)
                v=self.save()['space']
                assert v['layer']==n,(n,v['layer'])
                if not sequence or sequence[-1]!=v['round']:sequence.append(v['round'])
                if v['round']==10:break
        finally:
            pad.run('pad','trigger','right',0)
        self.wait(.31)
        s=self.record('gate'+str(n))
        assert s['pit']==q and v['round']==10 and sequence==list(range(11)),sequence
        assert sum(a.bit_count() for a in v['taken'])==1023
        assert set(volume())=={SEED}
        self.snap('gate'+str(n))
        self.log['skies'].append(dict(sky=n,price=s['price'],tier=s['tier'],fleet=s['drones'],
            rounds=sequence,removed=len(cells)-1,exponent=n*10+10,relics=v['relics']))
        self.wait(5.1)
        if s['tier']<10:
            self.action('r',.14,.90)
            assert not self.save()['space']['away']
        elif n<8:
            self.sky(n+1,lane)

    def campaign(self):
        self.opening()
        s=self.save()
        self.log.update(hand=s['pit']['hand'],taps=s['taps'],opening=self.summary)
        s=self.record('online')
        self.snap('online')
        for _ in range(340):
            t=s['tier']
            if t==10:break
            kit=next((k for k in [2,1,3,0] if s['rig']['levels'][k]<2),None)
            if kit is not None and chips(s)>=1<<s['rig']['levels'][kit]:
                self.select(7)
                self.action('r')
                for _ in range(abs(kit-1)):self.action('rb' if kit>1 else 'lb',.15,.04)
                self.action('r')
                self.action('l')
                levels=s['rig']['levels'][:]
                levels[kit]+=1
                s=self.record('kit'+str(kit))
                assert s['rig']['levels']==levels
                continue
            next_slot=pad.objective(s)
            if next_slot==1:
                self.wait(2.42)
                s=self.save()
                continue
            cost={2:8+5*t,3:13+6*t,4:22+9*t,8:48+32*t+2*t*t}[next_slot] << (s['drill']+s['price'])
            if s['credits']<cost:
                self.wait(2.07)
                s=self.save()
                continue
            self.select(next_slot)
            self.action('r',.14,.26)
            if next_slot==8 and t%2:
                self.snap('plan'+str(t))
                self.action('r',.14,.26)
            field={2:'drill',3:'price',4:'drones',8:'tier'}[next_slot]
            update=self.save()
            assert update[field]==s[field]+1,(field,pad.info(s),pad.info(update),pad.slot())
            s=update
            if s['tier']!=t:
                self.record('tier'+str(t+1))
                self.snap('home'+str(t+1))
                self.wait(11.72 if t==9 else 5.0)
                if (t+1)%2==0:self.sky(t//2)
                s=self.save()
        assert s['tier']==10 and s['space']['round']==10 and s['space']['layer']==8
        self.snap('fork')
        assert not s['space']['outcome']
        self.action('r',.14,7.65)
        assert self.save()['space']['outcome']==1 and not volume()
        self.snap('plant')
        self.action('r',.16,.78)
        assert set(volume())=={SEED}
        self.action('r',.17,7.62)
        s=self.record('win')
        v=s['space']
        assert v['outcome']==2 and v['endings']==3 and v['relics']==511 and not volume()
        assert s['feeds']>=40 and s['drill']==30 and s['price']==20
        self.snap('feed')
        self.action('l',.15,.64)
        s=self.record('home')
        assert not s['space']['away'] and self.pos()[1]==97
        self.log.update(ending=v['endings'],keepsakes=v['relics'].bit_count(),landed=True,
            physical=sum(r['removed'] for r in self.log['skies']),seconds=self.frames/self.rate)
        print('FACTORY',self.log['physical'],'sites, endings',v['endings'],'relics',v['relics'],
              'kept all',s['drones'],'drones, hand',s['pit']['hand'],flush=True)


if __name__=='__main__':
    p=argparse.ArgumentParser()
    p.add_argument('world')
    p.add_argument('name')
    a=p.parse_args()
    f=Factory(a.world,a.name,False)
    f.dest=pad.HOME/'test-milestones'/a.name
    f.dest.mkdir(parents=True,exist_ok=True)
    f.marks=[]
    f.log=dict(events=[],skies=[])
    try:
        f.campaign()
    finally:
        f.log['seam']=f.marks
        (f.dest/'report.json').write_text(json.dumps(f.log,indent=2)+'\n')
        f.finish()
