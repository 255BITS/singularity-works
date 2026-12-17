"""Final low-discrepancy calibration and independent selection.

Small conditional branches can be rarer than the sampling noise in a
minibatch. Use scrambled Sobol inputs to represent these thin branches.
All fits start from ParticleGAN weights. Selection compares both training
lineages and the unmodified reference before opening the test set.
"""
import argparse
from concurrent.futures import ProcessPoolExecutor
import json
import multiprocessing
from pathlib import Path

import torch
from train import ROWS, NAMES, batch
from compare import snapshot
from refine import (FIT_MULTIPLE, SELECT_MULTIPLE, NOVEL, transport, validation,
                    calibrate, save)

FIT = 770533
VALID = 991697
STEPS = 1200


def design(name,seed,repeat):
    count = ROWS*repeat
    engine = torch.quasirandom.SobolEngine(12,scramble=True,seed=seed+NAMES.index(name)*131)
    variables = iter(engine.draw(count).T.contiguous())
    return batch(name,count,None,design=variables).clamp(-1.15,1.15).numpy()


def run(arg):
    root, name = arg
    torch.set_num_threads(1)
    torch.use_deterministic_algorithms(True)
    valid = validation(name,design(name,VALID,SELECT_MULTIPLE))
    options = {'baseline': root/'baseline', 'adversarial': root/'candidates/adversarial'}
    if name not in NOVEL:
        options['previous'] = root/'candidates/previous'
    with torch.no_grad():
        initial={k:round(valid(snapshot(d,name)[1]),8) for k,d in options.items()}
    source = min(initial,key=initial.get)
    objective = transport(name,design(name,FIT,FIT_MULTIPLE))
    score, weights, meta, trace = calibrate(name,options[source],objective,valid,STEPS,.23)
    if trace[0][1]>round(score,8):
        meta['balanced_from']=source
        meta['balanced_seed']=FIT
    save(root/'balanced',name,weights,meta)
    log=dict(start=source,validation=initial,trace=trace,final=meta['sha256'])
    (root/'balanced'/(name+'.curve')).write_text(json.dumps(log)+'\n')
    print(f"{name:11s}  {initial['baseline']:.6f}  {initial[source]:.6f}  {score:.6f}  {source}",flush=True)


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root',type=Path,required=True)
    parser.add_argument('--jobs',type=int,default=1)
    parser.add_argument('--names',nargs='+',choices=NAMES,default=NAMES)
    args=parser.parse_args()
    torch.set_num_threads(1)
    tasks=[(args.root,k) for k in args.names]
    if args.jobs==1:
        for task in tasks:
            run(task)
    else:
        with ProcessPoolExecutor(args.jobs, mp_context=multiprocessing.get_context('fork')) as pool:
            list(pool.map(run,tasks))
