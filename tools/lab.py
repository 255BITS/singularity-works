#!/usr/bin/env python3
"""Build a self-contained viewer directly from the shipped neural weights."""
import base64
from hashlib import sha256
import ast
import json
from pathlib import Path
import tomllib
from zipfile import ZipFile

BASE=Path(__file__).resolve().parents[1]
def literal(path,key):
    return ast.literal_eval(next(n.value for n in ast.parse(path.read_text()).body
        if isinstance(n,ast.Assign) and getattr(n.targets[0],'id',None)==key))

def build():
    # All inputs are ordinary source files, little-endian floats and JSON.
    training=BASE/'training'
    names=literal(training/'train.py','NAMES')
    panels=literal(training/'plot.py','panels')
    assert len(names)==32 and sorted(x[0] for x in panels)==sorted(names)
    audit=json.loads((training/'audit.json').read_text())
    report={r['name']:r for r in audit['models']}
    jobs={cols[1].strip().lower():cols[2].strip() for line in (training/'README.md').read_text().splitlines()
          if line.startswith('| ') and len(cols:=line.split('|'))==4 and cols[1].strip().lower() in names}
    assert sorted(jobs)==sorted(names)
    def encoded(b,expected):
        assert len(b)==17168 and sha256(b).hexdigest()==expected
        return base64.b64encode(b).decode('ascii')
    rows=[]
    with ZipFile(training/'reference-1.3.zip') as old,ZipFile(training/'reference-200.zip') as early:
        for k,desc in panels:
            r=report[k]
            f=k+'.pgn'
            reference=old if r['baseline_source']=='1.3.0' else early
            rows.append(dict(name=k,index=names.index(k),detail=desc,job=jobs[k],
                baseline=r['baseline_source'],score=[r['test_before'],r['test_after']],
                digest=r['final_sha256'],data=[
                    encoded(reference.read(f),r['baseline_sha256']),
                    encoded((BASE/'models'/f).read_bytes(),r['final_sha256'])]))
    version=tomllib.loads((BASE/'horizon-mod.toml').read_text())['version']
    path=BASE/'dist'/f'Singularity-Works-{version}-ParticleGAN.html'
    path.parent.mkdir(exist_ok=True)
    template=(BASE/'tools/lab.html.in').read_text()
    assert template.count('@@WEIGHTS@@')==1
    path.write_text(template.replace('@@WEIGHTS@@',json.dumps(rows,separators=(',',':'))))
    return path

if __name__=='__main__':
    print(build())
