"""Edit real Horizon 1080p30 takes and their local mixer outputs.

Run after the ignored audio::mix_studio_take test has rendered each cue
sheet. No network, voice recording, external art or music is involved.
"""
from pathlib import Path
import argparse
import json
import subprocess
from array import array
from tempfile import TemporaryDirectory

FPS = 30
RATE = 16000
FULL = {'Hunger':'Copper','First-Flight':'CopperVideo','Twin-Hold':'WingsVideo','Little-Blue':'MarbleVideo'}
FULL['Devour']='Flood'
# Source, in frame, exclusive out frame, chapter title.
EDITS = {
    'Tendrils': [
        ('Jaws', 514, 797, 'The first tendril'),
        ('Jaws', 937, 1059, 'Twin jaw'),
        ('Jaws', 1211, 1329, 'Fang'),
        ('Jaws', 1481, 1601, 'Ripper'),
        ('Jaws', 1752, 1871, 'Maw'),
        ('Jaws', 2023, 2142, 'Crusher'),
        ('Jaws', 2294, 2412, 'Rift'),
        ('Jaws', 2473, 2768, 'World Eater'),
        ('Fans', 54, 459, 'The Garden'),
        ('Fans', 575, 745, 'Inside the cut'),
        ('Cilia', 33, 270, 'One thousand and twenty-four eyes'),
        ('Cilia', 508, 645, 'The last upgrade'),
        ('Cilia', 1180, 1618, 'A clean plate'),
    ],
    'Swarm': [
        ('Frenzy', 31, 342, 'The living drill'),
        ('Frenzy', 529, 775, 'Down to deepslate'),
        ('Remains', 83, 263, 'The same quarry after the swarm'),
        ('Remains', 327, 439, 'Recall'),
        ('Canopy', 16, 101, 'Eat a planet'),
        ('Canopy', 152, 379, 'The Garden'),
        ('Canopy', 434, 842, 'On the surface'),
        ('Flood', 1622, 1782, '128 × 2'),
        ('Flood', 3773, 3947, '256 × 2'),
        ('Flood', 5214, 5464, '512 × 2'),
        ('Flood', 6413, 7082, 'The last delivery'),
    ],
    'Orbit': [
        ('Flow', 12, 138, 'A second drone'),
        ('Flow', 233, 391, 'The quarry'),
        ('Flow', 467, 699, 'Four drones'),
        ('Flow', 1224, 1426, 'Eight drones'),
        ('Flow', 1688, 1930, 'Ten drones'),
        ('Flow', 2270, 2603, 'The copper belt'),
        ('Solar', 3302, 3492, 'One more load'),
        ('Solar', 3748, 3906, 'Honeycomb moon'),
        ('Solar', 5057, 5228, 'Little blue'),
        ('Solar', 6045, 6354, 'Half a world'),
        ('Solar', 7205, 7463, 'The ringmaker'),
        ('Solar', 9090, 9353, 'Sunday system'),
        ('Solar', 9747, 9952, 'Binary nursery'),
        ('Solar', 10583, 10782, 'Two to the sixtieth'),
        ('Solar', 11700, 11925, 'Pinwheel'),
        ('Solar', 12303, 12510, 'The deep field'),
        ('Last', 8, 175, 'Everything'),
        ('Last', 1034, 1474, 'The last block'),
    ],
    'Launch': [
        ('CopperVideo', 23, 188, 'The fourth block'),
        ('CopperVideo', 246, 343, 'Ore radar'),
        ('CopperVideo', 459, 853, 'Sixteen cuts and a first flight'),
        ('CopperVideo', 979, 1208, 'The Steward'),
        ('BranchVideo', 53, 354, 'The second workshop'),
        ('MarbleVideo', 45, 180, 'Six machines and a new planet'),
        ('MarbleVideo', 1356, 1617, 'Half the sky in one trip'),
        ('SystemVideo', 1223, 1360, 'A world in one mouthful'),
        ('PinwheelVideo', 1091, 1191, 'All the stars agree'),
        ('FinaleVideo', 1342, 1716, 'One last block'),
    ],
    'Quarry': [
        ('FirstFilm',8,275,'A copper seam and a lamp'),
        ('FirstFilm',275,631,'First sale, first drone'),
        ('StripFilm',280,539,'Mark the five by five strip'),
        ('StripFilm',582,729,'Across the factory'),
        ('StripFilm',842,951,'The pillar under the lamp'),
        ('StripFilm',1124,1227,'Through the granite'),
        ('StripFilm',1388,1476,'Into the amethyst seam'),
        ('StripFilm',1610,1686,'Cutting below the lights'),
        ('StripFilm',2148,2234,'Deep slate'),
        ('StripFilm',2540,2759,'Bedrock'),
        ('StripFilm',3223,3399,'Time to feed Pip'),
    ],
    'Gameplay': [
        ('LightFilm',0,None,'The first meal and the lift'),
        ('ChoiceFilm',0,None,'A permanent invention'),
        ('DuskFilm',0,None,'The workshop at dusk'),
        ('GiftFilm',0,None,'Six gates and the last recording'),
        ('GrinFilm',0,None,'The living block'),
    ],
    'Reaction': [
        ('LightFilm',208,334,'First meal'),
        ('ChoiceFilm',146,314,'An upgrade'),
        ('DuskFilm',50,234,'A favorite'),
        ('GrinFilm',51,301,'Still hungry'),
    ]
}


def full_take(root, target, edit, threads):
    """Encode an uncut Horizon movie and the 16 kHz cue mix for a TV decoder."""
    key=FULL[edit]
    base=root/key
    meta=json.loads((base/'export.json').read_text())
    assert meta['spec']['size']==[1920,1080] and meta['spec']['fps']==[30,1]
    audio=base/(key+'.s16le')
    assert abs(audio.stat().st_size/2-meta['frames_written']*RATE/FPS)<2
    version={'Devour':'1.5.0','Hunger':'1.4.0'}.get(edit,'1.3.0')
    dest=target/f'Singularity-Works-{version}-{edit}.mp4'
    if edit=='Devour':
        # The uncut planet takes several minutes. Spend a fixed byte
        # budget on the fastest sections without dropping a frame.
        seconds=meta['frames_written']/FPS
        kbps=int(95_000*8/seconds)-128
        with TemporaryDirectory() as folder:
            source=['ffmpeg','-nostdin','-loglevel','error','-y','-threads','3',
                    '-i',str(base/'video.mp4')]
            video=['-map','0:v:0','-filter_threads','2','-pix_fmt','yuv420p',
                   '-c:v','libx264','-preset','faster','-b:v',f'{kbps}k','-profile:v','high',
                   '-level','4.1','-g','90','-threads',str(threads),'-passlogfile',folder+'/pass']
            subprocess.run(source+video+['-pass','1','-an','-f','null','-'],check=True)
            subprocess.run(source+['-f','s16le','-ar',str(RATE),'-ac','1','-i',str(audio)]+video+[
                '-pass','2','-map','1:a:0','-c:a','aac','-ar','48000','-b:a','128k',
                '-movflags','+faststart','-metadata','title=Singularity Works · One whole planet',
                str(dest)],check=True)
        assert dest.stat().st_size<100_000_000
        print(dest.name,meta['frames_written'],'frames',flush=True)
        return
    subprocess.run(['ffmpeg','-nostdin','-loglevel','error','-y','-threads','3',
        '-i',str(base/'video.mp4'),'-f','s16le','-ar',str(RATE),'-ac','1','-i',str(audio),
        '-map','0:v:0','-map','1:a:0','-filter_threads','2',
        '-vf','scale=1920:1080:flags=lanczos+accurate_rnd+full_chroma_int,format=yuv420p',
        '-c:v','libx264','-preset','veryfast','-crf','16','-profile:v','high','-level','4.1',
        '-g','60','-threads',str(threads),'-c:a','aac','-ar','48000','-b:a','128k',
        '-movflags','+faststart','-metadata','title=Singularity Works · '+edit.replace('-',' '),
        str(dest)],check=True)
    print(dest.name,meta['frames_written'],'frames',flush=True)


def make(root, target, edit, threads):
    if edit in FULL:
        return full_take(root,target,edit,threads)
    with TemporaryDirectory() as folder:
        tmp=Path(folder)
        audio=array('h')
        chapters=';FFMETADATA1\n'
        args,filters=[],[]
        frames=0
        for i,(key,lo,hi,title) in enumerate(EDITS[edit]):
            base=root/key
            meta=json.loads((base/'export.json').read_text())
            assert meta['spec']['size']==[1920,1080] and meta['spec']['fps']==[30,1]
            num=meta['frames_written']
            hi=hi or num
            assert 0<=lo<hi<=num
            n=hi-lo
            # Seek to the cut before decoding. Both input and output are 30 fps.
            args+=['-threads','2','-ss',f'{lo/FPS:.7f}','-t',f'{(n+1)/FPS:.7f}',
                   '-i',str(base/'video.mp4')]
            # Keep a steady cadence and let each action play at actual speed.
            filt=f'[{i}:v]trim=start_frame=0:end_frame={n},setpts=PTS-STARTPTS'
            if i>0 and edit not in ('Launch','Orbit','Swarm','Tendrils'):filt+=',fade=t=in:s=0:n=4'
            if i==len(EDITS[edit])-1:filt+=f',fade=t=out:s={n-12}:n=12'
            filters.append(filt+f'[v{i}]')
            wave=array('h')
            wave.frombytes((base/(key+'.s16le')).read_bytes())
            assert abs(len(wave)-num*RATE/FPS)<2
            start=lo*RATE//FPS
            stop=hi*RATE//FPS
            clip=wave[start:stop]
            for j in range(RATE//25):
                a=j*25/RATE
                clip[j]=int(clip[j]*a)
                clip[-1-j]=int(clip[-1-j]*a)
            audio.extend(clip)
            chapters+=f'[CHAPTER]\nTIMEBASE=1/{FPS}\nSTART={frames}\nEND={frames+n}\ntitle={title}\n'
            frames+=n
        assert abs(len(audio)-round(frames*RATE/FPS))<6
        assert 0<max(audio)<32000 and min(audio)>-32000
        (tmp/'mix.pcm').write_bytes(audio.tobytes())
        (tmp/'chapters.txt').write_text(chapters)
        total=len(filters)
        filters.append(''.join(f'[v{i}]' for i in range(total))+f'concat=n={total}:v=1:a=0,format=yuv420p[out]')
        version={'Tendrils':'1.6.0','Swarm':'1.5.0','Orbit':'1.4.0','Launch':'1.3.0', 'Quarry':'1.2.0'}.get(edit,'1.1.0')
        output=target/f'Singularity-Works-{version}-{edit}.mp4'
        limit=[]
        if edit in ('Swarm','Tendrils'):
            rate=int(94_000*8*FPS/frames)-128
            limit=['-maxrate',f'{rate}k','-bufsize',f'{rate*2}k']
        subprocess.run(['ffmpeg','-hide_banner','-nostdin','-loglevel','error','-y',
                         '-filter_complex_threads','2',*args,'-f','s16le','-ar',str(RATE),'-ac','1',
                         '-i',str(tmp/'mix.pcm'),'-f','ffmetadata','-i',str(tmp/'chapters.txt'),
                         '-filter_complex',';'.join(filters),'-map','[out]','-map',f'{total}:a',
                         '-map_chapters',str(total+1),'-metadata',f'title=Singularity Works · {edit}',
                         '-c:v','libx264','-profile:v','high','-threads',str(threads),'-preset','veryfast',
                         '-crf','15' if edit=='Reaction' else '18','-g','60','-fps_mode','cfr','-c:a','aac','-b:a','128k',
                         *limit,'-ar','48000','-movflags','+faststart',str(output)],check=True)
        check=json.loads(subprocess.check_output(['ffprobe','-v','error','-of','json',
            '-show_streams','-show_chapters',str(output)]))
        # The MP4 muxer also writes a binary chapter stream.
        v,a=[s for s in check['streams'] if s['codec_type'] in ('video','audio')]
        assert v['width']==1920 and v['height']==1080 and v['pix_fmt']=='yuv420p'
        assert int(v['nb_frames'])==frames and a['codec_name']=='aac'
        assert abs(float(a['duration'])-float(v['duration']))<.04
        assert len(check['chapters'])==total
        if limit:assert output.stat().st_size < 100_000_000
        print(output.name,frames,'frames',round(frames/FPS,2),'seconds',flush=True)


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--root',type=Path,default=Path('target/below/studio'))
    parser.add_argument('--out',type=Path,default=Path('dist'))
    parser.add_argument('--threads',type=int,default=4)
    parser.add_argument('--cuts',nargs='+',choices=[*EDITS,*FULL],default=['Reaction','Gameplay'])
    args=parser.parse_args()
    args.out.mkdir(exist_ok=True,parents=True)
    for item in args.cuts:make(args.root,args.out,item,args.threads)
