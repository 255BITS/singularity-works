"""Inspect the actual files compiled into the mod. No pickle deserialization."""
import argparse
import hashlib
import json
from pathlib import Path
import struct
import numpy as np

ROOT = Path(__file__).resolve().parents[1] / 'models'
NAMES = 'appetite aurora bloom charter chord dentition gaze geode instinct lattice prospector pulse rapture reflex resonance roots tendril vein vortex weather approval writhe nursery rift'.split()
NAMES.extend("reach grip pull forage fracture swarm gullet eclipse".split())


def evaluate(name, files=ROOT):
    meta = json.loads((files / f"{name}.json").read_text())
    data = (files / f"{name}.pgn").read_bytes()
    assert hashlib.sha256(data).hexdigest() == meta["sha256"]
    assert struct.unpack('<4sHH', data[:8]) == (b'PGN1', 32, 1536)
    weights = np.frombuffer(data[8:], dtype='<f4')
    points = weights[:3072].reshape(-1, 2)
    i = 3072
    for a, b in [(2, 32), (32, 32), (32, 2)]:
        matrix = weights[i:i+a*b].reshape(b, a)
        points = points @ matrix.T + weights[i+a*b:i+a*b+b]
        i += a*b+b
        if b != 2:
            points = np.maximum(points, points*.2)
    assert len(weights) == i and np.isfinite(points).all()
    assert np.allclose(points[[0, 17, 322, 910, 1535]], meta['reference'], atol=1e-4)
    assert meta['mean_prior_change'] > 0
    assert meta['w1'] < min(.12, .8*meta['w1_initial'])
    return meta, points


def inspect(name, files, reference=None):
    meta, points = evaluate(name, files)
    if reference is not None:
        reference.mkdir(parents=True,exist_ok=True)
        (reference/f"{name}.f32").write_bytes(points.astype("<f4").tobytes())
    calibration = f"  calibration {meta['calibration_selected']}/{meta['calibration_steps']}" if 'calibration_steps' in meta else ''
    print(f"{name:10}  {meta['selected_step']:3}/{meta['trained_steps']:3}{calibration}  W1 {meta['w1_initial']:.4f} -> {meta['w1']:.4f}")
    if name in ('rapture','reach','pull'):
        means = [((points[((points[:,0]/.6+2).astype(int).clip(0,3)==i),1]+1)*.5).clip(0,1).mean()
                 for i in ([2,3,1,0] if name=='reach' else range(4))]
        assert min(np.diff(means))>.04
        print(" "*12+"strength by trigger",np.round(means,4))
        return
    if name not in ('appetite', 'instinct', 'reflex', 'prospector', 'approval', 'geode', 'weather', 'chord','forage'):
        return
    if name == 'chord':
        boundary = [-np.inf, -.675, -.225, .225, .675, np.inf]
        allowed={(0,2),(0,3),(1,3),(2,4),(2,0),(3,1),(3,4),(4,2),(4,0)}
        notes=np.rint(points/.45+2.).astype(int).clip(0,4)
        assert sum(tuple(row) in allowed for row in notes) >= .985*len(notes)
    else:
        boundary = [-np.inf, -.60, 0., .60, np.inf]
    freq, _ = np.histogram(points[:, 0], boundary)
    print(" "*12 + "prior rows per group", freq)
    assert np.min(freq) > 25
    if name in ('appetite', 'instinct', 'reflex', 'prospector', 'approval','forage'):
        bins = np.histogram2d(*points.T, bins=[boundary, boundary])[0]
        probabilities = bins / bins.sum(axis=1, keepdims=True)
        print(probabilities.round(2))
        if name=='forage':
            assert min(probabilities[-1])>.18 and probabilities[0,0]>.80
            assert max(np.diff(probabilities[:,0]))<0
        else:
            assert (probabilities.argmax(axis=1) == np.arange(4)).all()


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--models', type=Path, default=ROOT)
    parser.add_argument('--reference',type=Path,help="write every output pair for native cross-checks")
    args = parser.parse_args()
    root = args.models
    assert {p.stem for p in root.glob("*.pgn")} == set(NAMES)
    for model in NAMES:
        inspect(model, root, args.reference)
