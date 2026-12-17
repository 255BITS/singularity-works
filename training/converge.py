"""Continue the winning lineage on two new low-discrepancy target streams.

Use twice as many angles as in the earlier fits, with a different Sobol draw
for each half. The starting point remains eligible throughout. Rank exports
by mean validation error over two independent scrambles and grids of rays.
"""
import argparse
from concurrent.futures import ProcessPoolExecutor
import json
import multiprocessing
from pathlib import Path

import torch
from balance import VALID, design
from train import NAMES
from refine import (FIT_MULTIPLE, SELECT_MULTIPLE, AXES, validation,
                    transport, calibrate, save)

SEEDS = (1190467,1317811)
LAST_VALID = 1528757
LAST_AXES = 89
EXTRA = 2400


def run(job):
    root,name=job
    torch.set_num_threads(1)
    torch.use_deterministic_algorithms(True)
    print('converging',name,flush=True)
    start=root/'balanced'
    previous=json.loads((start/(name+'.curve')).read_text())
    val1=validation(name,design(name,VALID,SELECT_MULTIPLE))
    val2=validation(name,design(name,LAST_VALID,SELECT_MULTIPLE),LAST_AXES,.817)
    history=[]
    def score(pts):
        a,b=val1(pts),val2(pts)
        history.append([round(a,9),round(b,9)])
        return (a+b)*.5
    # Interleave the two angular grids. Every step sees a stratified set
    # of 16 projections. In each epoch every direction is used exactly once.
    streams=[transport(name,design(name,s,FIT_MULTIPLE),.19+.5*i)
             for i,s in enumerate(SEEDS)]
    objective=tuple(torch.stack(pair,dim=1).flatten(0,1) for pair in zip(*streams))
    assert len(objective[0])==2*AXES
    value,raw,info,trace=calibrate(name,start,objective,score,EXTRA,.24)
    winner=info['calibration_selected'] if info['sha256']!=previous['final'] else 0
    if winner:
        info['continuation_seeds']=SEEDS
        info['continuation_selected']=winner
    assert abs(history[0][0]-min(v for _,v in previous['trace']))<1e-7
    assert abs(value-min(v for _,v in trace))<1e-7
    assert abs(value-dict(trace)[winner])<1e-7
    dest=root/'final'
    save(dest,name,raw,info)
    log=dict(start=previous['final'],final=info['sha256'],selected=winner,steps=EXTRA,
             validation=history,trace=trace)
    (dest/(name+'.curve')).write_text(json.dumps(log)+'\n')
    print(f"{name:11} {trace[0][1]:.7f} -> {value:.7f}   {100*(1-value/trace[0][1]):.2f}%   {winner}/{EXTRA}",flush=True)


if __name__=='__main__':
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--root',type=Path,required=True)
    ap.add_argument('--jobs',type=int,default=1)
    ap.add_argument('--names',nargs='+',choices=NAMES,default=NAMES)
    args=ap.parse_args()
    torch.set_num_threads(1)
    jobs=[(args.root,n) for n in args.names]
    if args.jobs==1:
        for task in jobs:
            run(task)
    else:
        with ProcessPoolExecutor(args.jobs,mp_context=multiprocessing.get_context('fork')) as pool:
            list(pool.map(run,jobs))
