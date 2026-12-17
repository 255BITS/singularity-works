"""Validate saved weights against training-independent particle draws."""
import argparse
import json
import struct
import hashlib
from pathlib import Path
from statistics import mean
import torch
import numpy as np
from train import ROOT, NAMES, ROWS, HIDDEN, batch, dense, distance


def measured(path, name):
    meta = json.loads((path / f'{name}.json').read_text())
    blob = (path / f'{name}.pgn').read_bytes()
    assert hashlib.sha256(blob).hexdigest() == meta['sha256']
    assert struct.unpack('<4sHH', blob[:8]) == (b'PGN1', HIDDEN, ROWS)
    floats = torch.from_numpy(np.frombuffer(blob[8:], dtype='<f4').copy())
    latent = floats[:ROWS * 2].reshape(ROWS, 2)
    generator = dense(2, 2, 0)
    generator.requires_grad_(False)
    params = floats[ROWS * 2:]
    assert sum(p.numel() for p in generator.parameters()) == len(params)
    torch.nn.utils.vector_to_parameters(params, generator.parameters())
    points = generator(latent)
    assert torch.isfinite(points).all()
    assert torch.allclose(points[[0,17,322,910,1535]], torch.tensor(meta['reference']), atol=1e-5)

    def evaluate(seed):
        target = batch(name, ROWS, torch.Generator().manual_seed(seed))
        return distance(points, target)

    chosen = evaluate(200)
    assert abs(chosen - meta['w1']) < 1e-5
    errors = [evaluate(i) for i in range(701,709)]
    assert max(errors) < min(0.12, meta['w1_initial'] * .8)
    return dict(name=name, start=meta['w1_initial'], selected=round(chosen, 6),
                mean=round(mean(errors), 6), worst=round(max(errors), 6))


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--models', type=Path, default=ROOT)
    args = parser.parse_args()
    torch.set_num_threads(1)
    for name in NAMES:
        entry = measured(args.models,name)
        print('{name:10s}  {start:.5f}  {selected:.5f}  {mean:.5f}  {worst:.5f}'.format(**entry))
