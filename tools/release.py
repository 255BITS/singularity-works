#!/usr/bin/env python3
"""Pack the compiled mod, a pristine world and a TV preset. No home folder reads."""
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED, ZIP_STORED
from create_world import write_world
from lab import build as build_lab
import argparse
import hashlib
import json
import gzip
import shutil
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'dist'
MOD = ROOT / 'target/horizon-mod/singularity_works.hmod'
manifest = tomllib.loads((ROOT/'horizon-mod.toml').read_text())
base = 'Singularity-Works-' + manifest['version']


def check_movie(path):
    """Check optional media only on workstations with FFmpeg."""
    if not shutil.which('ffprobe'):
        return
    raw = subprocess.check_output(['ffprobe','-v','error','-show_streams','-of','json',str(path)])
    tracks = {s['codec_type']:s for s in json.loads(raw)['streams']}
    v, a = tracks['video'], tracks['audio']
    assert v['codec_name']=='h264' and v['pix_fmt']=='yuv420p', path
    assert (v['width'],v['height'],v['avg_frame_rate'])==(1920,1080,'30/1'), path
    assert a['codec_name']=='aac' and int(a['sample_rate'])==48000, path
    assert abs(float(a['duration'])-float(v['duration'])) < .04, path


def put(target, key, data, executable=False):
    entry = ZipInfo(key)
    entry.external_attr = (0o100755 if executable else 0o100644) << 16
    entry.compress_type = ZIP_STORED if key.endswith(('.hmod','.dat','.png','.jpg')) else ZIP_DEFLATED
    target.writestr(entry, data)


def pack_game():
    # Check the compiled module and source agree, even when there is an older build around.
    with ZipFile(MOD) as compiled:
        assert compiled.testzip() is None
        assert compiled.read('horizon-mod.toml') == (ROOT/'horizon-mod.toml').read_bytes()
        assert compiled.read('README.md') == (ROOT/'README.md').read_bytes()
        wasm = compiled.read('mod.wasm')
        assert b'studio_score' not in wasm and b'studio-cues.txt' not in wasm, 'Rebuild without SW_STUDIO_CUES'
        assert hashlib.sha512(wasm).hexdigest() == manifest['wasm']['sha512']
        models = sorted((ROOT/'models').glob('*.pgn'))
        assert len(models) == 32
        audit = json.loads((ROOT/'training/audit.json').read_text())
        measured = {r['name']:r['final_sha256'] for r in audit['models']}
        for model in models:
            expected = json.loads(model.with_suffix('.json').read_text())['sha256']
            assert expected == measured[model.stem], f'measure {model.name} before bundling'
            blob = model.read_bytes()
            assert hashlib.sha256(blob).hexdigest() == expected
            assert wasm.count(blob) == 1, f'rebuild to embed {model.name}'
        for source in (ROOT/'src').glob('*.rs'):
            assert compiled.read('src/'+source.name) == source.read_bytes(), f'rebuild for {source.name}'
    target = OUT/f'{base}.zip'
    with TemporaryDirectory() as tmp, ZipFile(target,'w') as out:
        fresh=Path(tmp)/'Hunger'
        write_world(fresh)
        assert (fresh/'horizon-mod-data/singularity_works/island.txt').read_bytes()==b'SW-2\n'
        for name in ['options','horizon-controller','horizon-graphics','horizon-mods']:
            put(out, name+'.txt', (ROOT/'tools/tv'/f'{name}.txt').read_bytes())
        put(out,'horizon-mods/'+MOD.name,MOD.read_bytes())
        for part in sorted(fresh.rglob('*')):
            if part.is_file():
                raw=part.read_bytes()
                if part.suffix=='.dat':
                    raw=gzip.compress(gzip.decompress(raw),mtime=0)
                put(out, 'saves/Hunger/'+part.relative_to(fresh).as_posix(),raw)
    return target


def pack_source():
    target = OUT/f'{base}-Source.zip'
    files = ['.gitignore','build.sh','Cargo.toml','Cargo.lock','horizon-mod.toml','icon.png','README.md',
             'playtest/REPORT.md','playtest/results.json']
    for folder,extensions in [('notices',['.txt']),('src',['.rs']),('models',['.json','.pgn']),('art',['.png']),
              ('tools',['.py','.rs','.in','.js','.txt','.sh','']),('training',['.md','.sh','.txt','.py','.png','.json','.c','.zip']),
              ('playtest',['.jpg','.json','.md'])]:
        files += [p.relative_to(ROOT).as_posix() for p in (ROOT/folder).rglob('*')
                  if p.is_file() and p.suffix in extensions and '__pycache__' not in p.parts]
    with ZipFile(target,'w') as out:
        for key in sorted(set(files)):
            path=ROOT/key
            put(out, 'singularity-works/'+key,path.read_bytes(),bool(path.stat().st_mode & 0o100))
    return target


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--game-only',action='store_true')
    args=parser.parse_args()
    OUT.mkdir(exist_ok=True)
    packed=[pack_game()]
    if not args.game_only: packed.append(pack_source())
    lines=[]
    for path in packed:
        with ZipFile(path) as z:
            assert z.testzip() is None
        lines.append(hashlib.sha256(path.read_bytes()).hexdigest()+'  '+path.name)
    if not args.game_only:
        lab = build_lab()
        lines.append(hashlib.sha256(lab.read_bytes()).hexdigest()+'  '+lab.name)
        for name in (f'{base}-4K.png',f'{base}-Everything.png',f'{base}-Hunger.mp4',
                     f'{base}-Tendrils.mp4',f'{base}-Swarm.mp4',f'{base}-Devour.mp4',
                     f'{base}-First-Flight.mp4',f'{base}-Orbit.mp4',f'{base}-Copper.png',f'{base}-Swarm.png'):
            asset=OUT/name
            if asset.is_file():
                if asset.suffix=='.mp4':
                    assert asset.stat().st_size < 100_000_000, asset
                    check_movie(asset)
                lines.append(hashlib.sha256(asset.read_bytes()).hexdigest()+'  '+name)
    (OUT/'SHA256SUMS').write_text('\n'.join(lines)+'\n')
    print(*lines,sep='\n')
