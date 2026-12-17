"""Read the exact little-endian files embedded by Horizon and evaluate with PyTorch."""
import hashlib
import struct
import json
import numpy as np
import torch
from train import ROWS, dense

def snapshot(root,name):
    meta=json.loads((root/(name+'.json')).read_text())
    raw=(root/(name+'.pgn')).read_bytes()
    assert hashlib.sha256(raw).hexdigest()==meta['sha256']
    assert struct.unpack('<4sHH',raw[:8])==(b'PGN1',32,ROWS)
    arr=torch.from_numpy(np.frombuffer(raw[8:],dtype='<f4').copy())
    g=dense(2,2,0)
    torch.nn.utils.vector_to_parameters(arr[2*ROWS:],g.parameters())
    pts=g(arr[:2*ROWS].view(-1,2))
    assert torch.isfinite(pts).all()
    assert torch.allclose(pts[[0,17,322,910,1535]],torch.tensor(meta['reference']),atol=1.e-5)
    return meta,pts
