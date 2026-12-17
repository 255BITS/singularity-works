"""Validate ParticleGAN snapshots, then fine-tune each generator and trainable prior.

Training, checkpoint selection and the final report have disjoint examples
and projection grids. Neither the calibration nor selection functions import
the reporting code. Files always stay outside the compiled model directory.
"""
import argparse
import hashlib
import json
import math
import multiprocessing
import struct
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from zipfile import ZipFile

import numpy as np
import torch
from compare import snapshot
from train import NAMES, ROWS, HIDDEN, batch, dense, distance

AXES = 192
BUDGET = 6000
STEPS = 1800
REFERENCE = Path(__file__).with_name("reference-1.3.zip")
FIT_SEED = 146349
SELECT_SEED = 149221
NOVEL = set("reach grip pull forage fracture swarm gullet eclipse".split())
SELECT_AXES = 53
SELECT_MULTIPLE = 160
FIT_MULTIPLE = 384


def draw(name, seed, multiple):
    # Bound both sides exactly as in the game.
    stream = torch.Generator().manual_seed(seed + 131*NAMES.index(name))
    return batch(name, ROWS*multiple, stream).clamp(-1.15, 1.15).numpy()


def basis(n, offset):
    theta = (np.arange(n) + offset)*np.pi/n
    return np.stack([np.cos(theta), np.sin(theta)], axis=1).astype(np.float32)


def projections(points, vectors):
    """Sort in groups to keep peak memory modest for CPU-only training."""
    for j in range(0, len(vectors), 6):
        values = vectors[j:j+6] @ points.T
        values.sort(axis=1)
        yield j, values.reshape(len(values), ROWS, -1)


def validation(name, target=None, axes=SELECT_AXES, offset=.361):
    # Interleaved order statistics give all 1,536 rows equal weight.
    # Store 20 per row during selection. audit.py compares every example.
    if target is None:
        target = draw(name, SELECT_SEED, SELECT_MULTIPLE)
    vectors = basis(axes,offset)
    atlas = np.empty((axes, ROWS, 20), np.float32)
    for j, p in projections(target, vectors):
        atlas[j:j+len(p)] = (p[:,:,3::8] + p[:,:,4::8])*.5

    def score(prediction):
        samples = prediction.detach().numpy().clip(-1.15, 1.15)
        x = vectors @ samples.T
        x.sort(axis=1)
        d = atlas - x[:,:,None]
        return float(np.abs(d, out=d).mean(dtype=np.float64))

    return score


def transport(name, target=None, offset=0.):
    """Optimal 1D medians (linear cost) and means (squared cost) per projection."""
    if target is None:
        target = draw(name, FIT_SEED, FIT_MULTIPLE)
    vectors = basis(AXES, offset)
    means = np.empty((AXES, ROWS), np.float32)
    medians = np.empty_like(means)
    for j, p in projections(target, vectors):
        means[j:j+len(p)] = p.mean(axis=2, dtype=np.float64)
        m = p.shape[2]//2
        medians[j:j+len(p)] = (p[:,:,m-1]+p[:,:,m])*.5
    return tuple(torch.from_numpy(v) for v in [vectors, means, medians])


def pack(net, z):
    return struct.pack('<4sHH', b'PGN1', HIDDEN, ROWS) + b''.join(
        v.detach().numpy().astype('<f4').tobytes() for v in (z, *net.parameters()))


def save(dest, name, raw, meta):
    dest.mkdir(exist_ok=True, parents=True)
    (dest/(name+'.pgn')).write_bytes(raw)
    (dest/(name+'.json')).write_text(json.dumps(meta,indent=2)+'\n')


def original(root, name):
    dest = root/'baseline'
    if name in NOVEL:
        path = root/'long_run/snapshots/0200'
        raw = (path/(name+'.pgn')).read_bytes()
        meta = json.loads((path/(name+'.json')).read_text())
    else:
        with ZipFile(REFERENCE) as z:
            raw = z.read(name+'.pgn')
            meta = json.loads(z.read(name+'.json'))
    assert hashlib.sha256(raw).hexdigest() == meta['sha256']
    save(dest,name,raw,meta)
    return dest


def calibrate(name, path, objective, valid, steps, scale=None):
    """Continue from a serialized adversarial checkpoint or the previous winner."""
    torch.manual_seed(1287)
    with torch.no_grad():
        base, x = snapshot(path, name)
        best = valid(x)
    raw = (path/(name+'.pgn')).read_bytes()
    w = torch.frombuffer(bytearray(raw[8:]),dtype=torch.float32)
    g = dense(2,2,0)
    torch.nn.utils.vector_to_parameters(w[2*ROWS:].clone(),g.parameters())
    z0 = w[:2*ROWS].view(-1,2)
    z = torch.nn.Parameter(z0.clone())
    assert pack(g,z)==raw
    info = base
    trace = [[0,round(best,8)]]
    # The previous release already received a short noisy calibration.
    # Begin those fits more gently to preserve thin branches.
    if scale is None:
        scale = .45 if 'calibration_selected' in base else 1.
    opt = torch.optim.Adam([{'params':g.parameters(),'lr':.00028*scale},
                            {'params':[z],'lr':.0028*scale}], betas=(.9,.98), foreach=False)
    anneal = torch.optim.lr_scheduler.CosineAnnealingLR(opt,T_max=steps)
    generator = torch.Generator().manual_seed(57213)
    vectors, means, medians = objective
    directions = len(vectors)
    assert directions%16==0
    stride = directions//16
    subgrid = torch.arange(0,directions,stride)
    check = batch(name,ROWS,torch.Generator().manual_seed(200))
    for step in range(1,steps+1):
        if (step-1)%stride==0:
            offsets = torch.randperm(stride, generator=generator)
        idx = subgrid + offsets[(step-1)%stride]
        x = g(z)
        pts = x.clamp(-1.15,1.15)
        proj = (vectors[idx]@pts.T).sort(dim=1).values
        delta = proj-medians[idx]
        # Warm up with broad transport, then sharpen thin structures. The
        # smooth absolute cost keeps gradients finite at tied projections.
        cost = (proj-means[idx]).square().mean()
        cost += .022*(delta.square()+(.00023+.002*(1-step/steps)**2)**2).sqrt().mean()
        cost += .000015*(z-z0).square().mean() + .15*(x-pts).square().mean()
        opt.zero_grad(set_to_none=True)
        cost.backward()
        opt.step()
        anneal.step()
        if step%50 and step!=steps:
            continue
        with torch.no_grad():
            x = g(z)
            value = valid(x)
            assert math.isfinite(value)
            trace.append([step, round(value,8)])
            if value >= best:
                continue
            best, raw = value, pack(g,z)
            info = dict(base, calibration_steps=steps, calibration_selected=step,
                        calibration_mean_shift=round((z-z0).abs().mean().item(),7),
                        before_calibration=base['sha256'],sha256=hashlib.sha256(raw).hexdigest(),
                        w1=round(distance(x,check),6), reference=x[[0,17,322,910,1535]].tolist(),
                        calibration_data=FIT_MULTIPLE*ROWS*(directions//AXES), calibration_axes=directions)
    return best, raw, info, trace


def run(spec):
    root, name, steps, previous_only = spec
    torch.set_num_threads(1)
    torch.use_deterministic_algorithms(True)
    print("refining",name,flush=True)
    valid = validation(name)
    baseline = original(root,name)
    with torch.no_grad():
        start, old = snapshot(baseline,name)
        initial = valid(old)
        curve = []
        gan_best = math.inf
        if not previous_only:
            for n in range(100,BUDGET+1,100):
                folder = root/f'long_run/snapshots/{n:04}'
                meta, pts = snapshot(folder,name)
                assert meta['trained_steps']==BUDGET and meta['selected_step']==n
                v = valid(pts)
                curve.append([n, round(v,8)])
                if v < gan_best:
                    gan_best, selected, source = v, meta, folder
            save(root/'best',name,(source/(name+'.pgn')).read_bytes(),selected)
    target = transport(name)
    # Include the unchanged game as a candidate. Comparing both starting
    # points *after* refinement avoids throwing away a good geometry.
    options = {'previous':baseline} if name not in NOVEL else {}
    if not previous_only:
        options['adversarial']=root/'best'
    best = initial
    winner = 'baseline'
    best_meta = start
    raw = (baseline/(name+'.pgn')).read_bytes()
    curves = {}
    for label, folder in options.items():
        dest = root/'candidates'/label
        trace_file = dest/(name+'.curve')
        if label=='previous' and trace_file.is_file():
            # Reuse a concurrent preliminary fit only for this exact budget.
            curve_info = json.loads(trace_file.read_text())
            assert curve_info['steps']==steps and curve_info['input']==start['sha256']
            meta,x = snapshot(dest,name)
            value = valid(x)
            blob, trace = (dest/(name+'.pgn')).read_bytes(), curve_info['curve']
            assert abs(value - min(d[1] for d in trace)) < 1.e-7
        else:
            value,blob,meta,trace = calibrate(name,folder,target,valid,steps)
            save(dest,name,blob,meta)
            trace_file.write_text(json.dumps(dict(steps=steps,input=start['sha256'] if label=='previous'
                                                else selected['sha256'],curve=trace))+'\n')
        curves[label] = trace
        if value < best:
            best,raw,best_meta,winner = value,blob,meta,label
    print(f'{name:11s} {initial:.6f} -> {best:.6f}  {winner}',flush=True)
    if previous_only:
        return
    save(root/'polished',name,raw,best_meta)
    decision = dict(name=name,source=winner,old_validation=round(initial,8),validation=round(best,8),
                    selected_gan=selected['selected_step'],validation_gan=curve,
                    validation_calibration=curves.get(winner,[[0,round(best,8)]]),
                    candidates=curves,steps=steps,
                    baseline=start['sha256'],checkpoint=selected['sha256'],final=best_meta['sha256'])
    (root/'polished'/(name+'.curve')).write_text(json.dumps(decision)+'\n')


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root',type=Path,required=True)
    parser.add_argument('--names',nargs='+',choices=NAMES,default=NAMES)
    parser.add_argument('--jobs',type=int,default=1)
    parser.add_argument('--steps',type=int,default=STEPS)
    parser.add_argument('--previous-only',action='store_true')
    args=parser.parse_args()
    assert args.steps>0 and args.jobs>0 and len(set(args.names))==len(args.names)
    tasks=[(args.root,name,args.steps,args.previous_only) for name in args.names
           if not args.previous_only or name not in NOVEL]
    torch.set_num_threads(1)
    if args.jobs==1:
        for task in tasks:
            run(task)
    else:
        with ProcessPoolExecutor(args.jobs, mp_context=multiprocessing.get_context('fork')) as pool:
            list(pool.map(run,tasks))
