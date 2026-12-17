"""Score and caption a continuous one-frame-per-second island_run capture.

Every displayed count is a checkpoint reading, never an interpolated
estimate. The audio is an original mix for this edit using the game's own
Chord and Pulse generators. The regular game uses src/audio.rs.
"""
from pathlib import Path
import argparse
import json
import math
import subprocess
import sys
import tempfile
import wave
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'training'))
from verify import evaluate

RATE = 32000
FPS = 30
STRIDE = 1
SPEED = FPS*STRIDE
HEAD = 39
TAIL = 90


def score(result, length, path):
    chords = evaluate('chord')[1].clip(-1.15,1.15)
    pulse = evaluate('pulse')[1].clip(-1.15,1.15)
    scale = np.array([261.63,293.66,329.63,392.,440.])
    events = result['events']
    out = np.zeros((round(length*RATE),2), dtype=np.float32)
    rng = np.random.default_rng(4048)
    tau = 2*np.pi

    def note(at,duration,freq,gain,pan=0.,style='bell'):
        start = round(at*RATE)
        end = min(len(out),start+round(duration*RATE))
        if start>=end: return
        t = np.arange(end-start,dtype=np.float64)/RATE
        q = t/duration
        ph = tau*freq*t
        if style=='bed':
            env = np.sin(np.pi*q)**2
            tone = np.sin(ph+.27*np.sin(1.39*t))+.26*np.sin(2.003*ph)+.08*np.sin(3.01*ph)
        elif style=='beat':
            env = np.minimum(1.,t*95)*(1.-q)**2.7
            v = ph+freq*.29*(1-np.exp(-12*t))
            tone = np.sin(v)+.32*np.sin(1.994*v)
        elif style=='chip':
            env = np.minimum(1.,t*700)*(1.-q)**4
            texture = rng.uniform(-1,1,len(t))
            tone = .48*np.sin(ph+2.9*(1-np.exp(-40*t)))+.42*texture
        else:
            env = np.minimum(1.,t*78)*np.exp(-3.75*q)*(1.-q)
            tone = np.sin(ph+.68*np.sin(2.001*ph)*np.exp(-9*q))
            tone += .19*np.sin(2.003*ph)+.08*np.sin(3.01*ph)
        out[start:end]+=np.outer(gain*tone*env, np.sqrt([1-pan,1+pan]))

    # The pace of the score follows the time-lapse. Draw scale pairs from
    # the saved number of cuts and pulse shapes from actual deliveries.
    dur = result['depleted_at']/SPEED
    step = dur/128
    first = HEAD/FPS
    for bar,base in enumerate([65.41,55.,73.42,49.,65.41,55.,49.,55.]):
        when = first+bar*16*step
        note(max(0,when-4*step),24*step,base,.161,-.1,'bed')
        note(max(0,when-3*step),23*step,base*1.5,.066,.24,'bed')
        note(when,16*step,base*2.006,.047,-.52,'bed')
    for i in range(128):
        event = events[min(len(events)-1,i*len(events)//128)]
        energy = event['cut']/result['target']
        lo,hi = sorted(scale[np.clip(np.rint(chords[event['cut']%len(chords)]/.45+2).astype(int),0,4)])
        a,b = pulse[event['trips']%len(pulse)]
        at = first+i*step
        if i%4 in (0,3):
            note(at,step*5.7,lo*(.5 if i%8==0 else 1),.091+.02*a,-.27)
            note(at+step*.46,step*3.6,hi,.053+.008*b,.46)
        if i%8==2 and i<100:
            note(at,step*5,2*hi,.035,-.46)
        if i%4==1 or (i>48 and i%4==3):
            note(at,.135,165+35*a,.032,.46*b,'chip')
        if i%4==0:
            note(at,.51,62+5*b,.056+energy*.12,0.,'beat')
            note(at+.263+.04*a,.42,79+6*b,.032+energy*.074,0.,'beat')
    end=first+dur
    note(end,2.9,196.,.16)
    note(end+.15,2.7,392.,.088)
    note(end+.48,3.25,65.4,.154,0.,'bed')
    note(end+1.14,.58,61.,.19,0.,'beat')
    note(end+1.45,.49,74.,.16,0.,'beat')
    for delay,mix in [(.19,.16),(.39,.115),(.57,.10),(.78,.065),(1.12,.045)]:
        n=round(RATE*delay)
        out[n:]+=mix*out[:-n,::-1]
    out[-RATE:]*=np.linspace(1.,0.,RATE)[:,None]
    out*=.69/max(float(np.max(np.abs(out))),.01)
    with wave.open(str(path),'wb') as w:
        w.setparams((2,2,RATE,0,'NONE','uncompressed'))
        w.writeframes((out*32767).astype('<i2').tobytes())


def timestamp(frame):
    cs=round(frame*100/FPS)
    return f'{cs//360000}:{cs//6000%60:02d}:{cs//100%60:02d}.{cs%100:02d}'


def labels(result,length,path):
    lines=['[Script Info]','ScriptType: v4.00+','PlayResX: 1920','PlayResY: 1080',
           'ScaledBorderAndShadow: yes','YCbCr Matrix: TV.709','',
           '[V4+ Styles]',
           'Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding',
           'Style: Counter,Lato Black,64,&H00F1F9FF,&H00FFFFFF,&H64120B12,&HB0170D19,-1,0,0,0,100,100,0,0,1,1.5,2,7,0,0,0,1',
           '', '[Events]', 'Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text']
    white='F1F9FF'
    amber='66D5FF'
    mint='CCFF8B'
    def label(x,y,size,text,color=white,anchor=7,space=0):
        return rf'{{\an{anchor}\pos({x},{y})\fs{size}\fsp{space}\c&H{color}&}}{text}'
    def bar(x,y,w,h,color):
        return rf'{{\an7\pos({x},{y})\c&H{color}&\bord0\shad0\p1}}m 0 0 l {w} 0 {w} {h} 0 {h}'
    def event(start,end,text,level=1):
        if end>start:
            lines.append(f'Dialogue: {level},{timestamp(start)},{timestamp(end)},Counter,,0,0,0,,{text}')
    event(0,length,label(62,53,26,'SINGULARITY WORKS',mint,space=4))
    event(0,length,label(62,92,55,'The last shift'))
    event(0,length,label(62,161,28,f'10 drones    /    {SPEED}× speed',amber))
    event(0,length,bar(1395,990,455,7,'503331'),0)
    events=result['events']
    for i,v in enumerate(events):
        a=0 if i==0 else HEAD+math.ceil(v['frame']/STRIDE)
        b=length if i==len(events)-1 else HEAD+math.ceil(events[i+1]['frame']/STRIDE)
        event(a,b,label(1852,863,63,f"{v['cut']:,} blocks cut",anchor=9))
        event(a,b,label(1852,938,31,f"{v['trips']:,} trips    /    {v['gems']} of 8 gold",amber,anchor=9))
        width=round(455*v['cut']/result['target'])
        if width:event(a,b,bar(1395,990,width,7,mint),1)
    path.write_text('\n'.join(lines)+'\n')


def make(video,counts,output):
    result=json.loads(counts.read_text())
    spec=json.loads((video.parent/'export.json').read_text())
    assert spec['spec']['fps']==[1,1] and spec['spec']['size']==[1920,1480]
    assert spec['frames_written']==result['total']
    assert result['events'][-1]['cut']==result['target']
    assert result['after']+result['target']-result['events'][0]['cut']==result['before']
    frames=math.ceil(result['total']/STRIDE)+HEAD+TAIL
    with tempfile.TemporaryDirectory() as tmp:
        tmp=Path(tmp)
        score(result,frames/FPS,tmp/'music.wav')
        labels(result,frames,tmp/'titles.ass')
        # Sample a continuous take, averaging very fast motion over three
        # adjacent samples to soften the rotors. Crop the test HUD margins.
        vf=(f'crop=1920:1080:0:200,tmix=frames=3:weights=1 6 1,'
            f"select='not(mod(n,{STRIDE}))',settb=1/{FPS},setpts=N,fps={FPS}:eof_action=pass,"
            f'tpad=start_mode=clone:start={HEAD}:stop_mode=clone:stop={TAIL+1},'
            f'trim=end_frame={frames},ass=titles.ass,fade=t=in:n=8,'
            f'fade=t=out:s={frames-23}:n=23')
        subprocess.run(['ffmpeg','-y','-v','error','-threads','4','-filter_threads','4',
                        '-i',str(video.resolve()),'-i','music.wav','-vf',vf,
                        '-map','0:v:0','-map','1:a:0','-c:v','libx264','-crf','17',
                        '-preset','fast','-threads','6','-pix_fmt','yuv420p','-r',str(FPS),
                        '-c:a','aac','-ar','48000','-b:a','176k','-movflags','+faststart',
                        '-metadata','title=Singularity Works • The last shift',
                        '-metadata',f'comment=Horizon at {SPEED}x, sampled counts, original ParticleGAN score.',
                        str(output.resolve())],cwd=tmp,check=True)
    print(f'{frames} frames at {FPS} fps, {result["total"]} seconds of play')


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('video',type=Path)
    parser.add_argument('counts',type=Path)
    parser.add_argument('output',type=Path)
    args=parser.parse_args()
    make(args.video,args.counts,args.output)
