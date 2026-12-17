"""Post-selection test of the files actually consumed by the game.

This module is never imported by the trainers. Comparisons use all particles,
clipped to the game's range, and equal weights for every target draw.
"""
import argparse
import json
from pathlib import Path
from statistics import mean
import numpy as np
import torch
from compare import snapshot
from train import NAMES, ROWS
from balance import FIT, VALID, STEPS as BALANCE_STEPS
from converge import EXTRA, LAST_AXES, LAST_VALID, SEEDS
from refine import (AXES, BUDGET, FIT_MULTIPLE, FIT_SEED, NOVEL, SELECT_AXES,
                    SELECT_MULTIPLE, SELECT_SEED, basis, draw, projections)

TEST_SEED, TEST_MULTIPLE, RAYS = 310711, 512, 83
TEST_OFFSET = .713
DECISIONS = ('appetite','instinct','reflex','forage','prospector','approval')
STRENGTH = ('rapture','reach','pull')


def discrete(name, pts):
    """Runtime groups, including exact conditional probabilities for all rows."""
    ids = (pts * np.float32(1.6666666) + 2.).astype(int).clip(0,3)
    counts = np.bincount(ids[:,0], minlength=4)
    if name in DECISIONS:
        mat = np.bincount(4*ids[:,0]+ids[:,1], minlength=16).reshape(4,4)
        assert min(counts)>0
        return (mat/counts[:,None]).round(6)
    if name in STRENGTH:
        assert min(counts)>0
        return np.array([np.quantile(((pts[ids[:,0]==k,1]+1)*.5).clip(0,1),
                                     (.10,.50,.90)) for k in range(4)]).round(6)
    return None


def transport_test(real, test, axes=RAYS, offset=TEST_OFFSET):
    vectors = basis(axes,offset)
    preds = [np.sort(vectors @ v.T,axis=1) for v in test]
    sums = np.zeros(len(test),np.float64)
    for j, p in projections(real,vectors):
        for k,x in enumerate(preds):
            delta = p - x[j:j+len(p),:,None]
            sums[k] += np.abs(delta,out=delta).sum(dtype=np.float64)
    return (sums/(axes*len(real))).round(8)


def histogram(points):
    # A second, two-dimensional check that does not project onto lines.
    # Average over coarse and fine bin widths to expose misplaced clumps.
    def bins(k):
        idx = ((points+1.15)*(k/2.3)).astype(int).clip(0,k-1)
        return np.bincount(idx[:,0]*k+idx[:,1],minlength=k*k)/len(points)
    return np.concatenate([bins(i) for i in (6,10,18)])/3


@torch.no_grad()
def audit_one(root, final, name):
    record=json.loads((root/'polished'/(name+'.curve')).read_text())
    before, middle, after = [snapshot(d,name) for d in [root/'baseline',root/'best',final]]
    balanced=json.loads((root/'balanced'/(name+'.curve')).read_text())
    assert [m[0]['sha256'] for m in (before,middle)] == [record[k] for k in ('baseline','checkpoint')]
    extra=json.loads((root/'final'/(name+'.curve')).read_text())
    assert extra['start']==balanced['final'] and after[0]['sha256']==extra['final']
    assert extra['trace'][-1][0]==EXTRA and len(extra['trace'])==len(extra['validation'])
    assert min(v for _,v in extra['trace'])==dict(extra['trace'])[extra['selected']]
    assert all(abs((a+b)*.5-v)<1e-7 for (a,b),(_,v) in zip(extra['validation'],extra['trace']))
    assert abs(extra['validation'][0][0]-min(v for _,v in balanced['trace']))<1e-7
    assert min(balanced['validation'].values())==balanced['trace'][0][1]
    assert balanced['trace'][-1][0]==BALANCE_STEPS
    assert min(v for _,v in balanced['trace'])<=balanced['validation']['baseline']
    models=[p.numpy().clip(-1.15,1.15) for _,p in (before,middle,after)]
    assert len(record['validation_gan'])==BUDGET//100
    assert record['validation_gan'][-1][0]==BUDGET
    assert middle[0]['selected_step']==record['selected_gan']
    assert min(v for _,v in record['validation_gan']) == dict(record['validation_gan'])[record['selected_gan']]
    curves=record['candidates']
    assert all(c[0][0]==0 and c[-1][0]==record['steps'] for c in curves.values())
    assert record['validation']==min([record['old_validation']]+[v for c in curves.values() for _,v in c])
    if record['source']!='baseline':
        assert min(v for _,v in record['validation_calibration'])==record['validation']
    # Each selected lineage is known before any of the test examples are drawn.
    real=draw(name,TEST_SEED,TEST_MULTIPLE)
    old,gan,new=transport_test(real,models).tolist()
    tv=[round(float(np.abs(histogram(v)-histogram(real)).sum()*.5),7) for v in models]
    # Additional small independent batches estimate sensitivity to sampling.
    replicates=[transport_test(draw(name,TEST_SEED+10000*k,96),models,29,.121+.13*k).tolist()
                for k in range(1,5)]
    data={}
    actual=discrete(name,real)
    if actual is not None:
        predicted=[discrete(name,v) for v in models]
        data={'measure':'response frequencies' if name in DECISIONS else 'P10, P50, P90',
              'expected':actual.tolist(),'observed':predicted[-1].tolist(),
              'max_absolute_error':[round(float(np.abs(a-actual).max()),6) for a in predicted]}
    print(f'{name:11s} {old:.6f}  {gan:.6f}  {new:.6f}  {100*(1-new/old):5.1f}%  '+balanced['start'],flush=True)
    return dict(name=name,baseline_source='step 200' if name in NOVEL else '1.3.0',
                baseline_sha256=record['baseline'],checkpoint_sha256=record['checkpoint'],
                final_sha256=extra['final'],balance=balanced,continuation=extra,source=balanced['start'],step=record['selected_gan'],
                batch=middle[0]['batch_size'],calibration_step=extra['selected'],
                validation_gan=record['validation_gan'],validation_calibration=curves.get(balanced['start'],[[0,record['old_validation']]]),
                candidates=curves,old_validation=record['old_validation'],validation=record['validation'],
                test_before=old,test_gan=gan,test_after=new,replicates=replicates,
                histogram_tv=tv,conditional=data)


def means(rows):
    return {k:round(mean(r[k] for r in rows),8) for k in ('test_before','test_gan','test_after')}


if __name__=='__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('--root',type=Path,required=True)
    parser.add_argument('--models',type=Path)
    parser.add_argument('--out',type=Path)
    args=parser.parse_args()
    root=args.root
    torch.set_num_threads(1)
    # Entire selection must be final before a single test result is read.
    assert all((root/'final'/(k+'.curve')).is_file() for k in NAMES)
    rows=[audit_one(root,args.models or root/'final',name) for name in NAMES]
    old=[r for r in rows if r['name'] not in NOVEL]
    novel=[r for r in rows if r['name'] in NOVEL]
    result=dict(metric='mean projected 1-Wasserstein distance after clamping to ±1.15',
                seed=TEST_SEED,seed_stride=131,axes=RAYS,angle_offset=TEST_OFFSET,
                reference_count=ROWS*TEST_MULTIPLE,particles=ROWS,
                validation_seed=SELECT_SEED,validation_count=ROWS*SELECT_MULTIPLE,
                validation_axes=SELECT_AXES,training_steps=BUDGET,calibration_axes=AXES,
                calibration_seed=FIT_SEED,calibration_samples=FIT_MULTIPLE*ROWS,
                calibration_steps=next(iter(rows[0]['candidates'].values()))[-1][0],
                balance_seed=FIT,balance_validation_seed=VALID,balance_steps=BALANCE_STEPS,
                extra_seeds=SEEDS,extra_validation_seed=LAST_VALID,extra_validation_axes=LAST_AXES,
                extra_steps=EXTRA,extra_axes=2*AXES,extra_samples=2*FIT_MULTIPLE*ROWS,
                mean=means(rows),returning=means(old),new=means(novel),models=rows)
    print('Shipped',result['returning'],'New',result['new'],flush=True)
    (args.out or root/'audit.json').write_text(json.dumps(result,indent=2)+'\n')
