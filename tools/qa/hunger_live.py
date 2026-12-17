"""Real-time check for a disposable, peaceful survival instance, using no exports."""
import json
import sys
import time
from supper_run import Cove, inventory, block, read, pad


class Live(Cove):
    def __init__(self, world, name):
        assert world.isalnum() and name.isalnum()
        self.name,self.world,self.stick=name,world,False
        self.rate=20
        self.commands,self.marks=[],[]
        self.frames=0
        pad.run('pad','family','xbox')
        pad.run('pad','release')
        self.start=self.save()['active_ticks']

    def wait(self,seconds):
        if seconds:
            time.sleep(seconds)
        self.frames+=round(seconds*self.rate)

    def shot(self,label):
        assert label.isalnum()
        pad.run('screenshot',str(pad.RUNTIME/(self.name+label+'.png')))

    def bench(self,label):
        result=pad.run('bench',5)
        (pad.RUNTIME/(self.name+label+'.json')).write_text(json.dumps(result,indent=2)+'\n')
        print('bench',label,str(result)[:200],flush=True)

    def finish(self):
        pad.run('pad','release')
        (pad.RUNTIME/(self.name+'.marks.json')).write_text(json.dumps(self.marks,indent=2)+'\n')

    def prepare(self):
        self.wait(3.)
        self.shot('Seam')
        self.bench('Start')
        self.mine()

    def give(self):
        a=self.mark('Ready')
        self.shot('Ask')
        self.select(1)
        self.wait(.25)
        self.shot('Held')
        self.select(0)
        self.wait(2.5)
        self.action('l',.15,.41)
        self.shot('Grip')
        pending=self.mark('Copper in transit')
        assert pending['inventory']['copper_ore']==a['inventory']['copper_ore']-1
        assert pending['mass']==1 and pending['credits']==0 and pending['flight']==1
        self.wait(.7)
        self.shot('Bite')
        self.wait(.71)
        self.shot('Smile')
        first=self.mark('Received')
        assert first['mass']==3 and first['credits']==1 and first['gifts']==1
        self.action('r',.18,.66)
        assert self.mark("Doubled pick")['bought']==1
        self.action('l',2.94,.25)
        assert self.mark("Held LT")['gifts']==2
        self.action('r',.18,.53)
        assert self.mark("Unlock pickup")['bought']==2
        self.action('l',.18,2.1)
        self.action('l',.18,2.1)
        assert self.mark("Hands off")['gifts']==4
        self.bench('Automatic')
        self.shot('Hungry')
        self.wait(2.)
        released=self.mark("Pack taken")
        assert released['pulled']>=1 and released['gifts']==4
        assert inventory()['diamond_pickaxe']==1

    def order(self):
        assert self.mark('Started from grown state')['bought']==2
        self.drone()
        self.shot('Drone')
        self.bench('FirstFlight')
        self.mark('Delivered')

    def expand(self):
        """Continue after order() and measure the busiest island scene."""
        self.look(0,1)
        tested=False
        for i in range(120):
            s,h=self.state()
            if h['bought']==10:break
            if h['bought']>=9 and not tested:
                self.shot('Many')
                self.bench('Siphon')
                self.shot('Arms')
                self.mark('Siphon')
                tested=True
            if h['credits']>=1<<h['bought']:
                self.action('r',.16,.45)
                assert self.mark('Upgrade')['bought']==h['bought']+1
            else:
                self.wait(1.91)
                if i%6==0:self.mark('Progress')
        assert self.save()['drones']==128 and tested
        self.mark('World Eater')
        self.look(180,4)
        self.bench('Fleet')
        self.select(0)
        pad.run('pad','trigger','left',1)
        try:
            self.wait(1.8)
            self.shot('Breakthrough')
            self.bench('Drill')
        finally:
            pad.run('pad','trigger','left',0)
        assert self.mark('Drilled')['bored']>0

    def finale(self):
        """Resume a real ninth-sky save without advancing the player."""
        self.wait(.88)
        self.shot('Opening')
        self.bench('Orbit')
        self.shot('World')
        self.mark('Resumed')
        self.wait(2.)
        self.shot('Fleet')
        self.orbit()
        self.wait(2.)
        self.shot('Home')
        self.mark('Fleet resumed')
        self.bench('Home')
        self.mark('After home benchmark')


if __name__=='__main__':
    assert len(sys.argv)==4 and sys.argv[3] in ('prepare','give','order','dinner','launch','finale')
    stage=sys.argv[3]
    game=Live(sys.argv[1],sys.argv[2])
    try:
        if stage in ('prepare','dinner','launch'):game.prepare()
        if stage in ('give','dinner','launch'):game.give()
        if stage in ('order','dinner','launch'):game.order()
        if stage=='launch':game.expand()
        if stage=='finale':game.finale()
    finally:game.finish()
