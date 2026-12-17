"""Optional CPU-only accelerator for the pinned upstream symmetric min-plus.

No changes are made to ParticleGAN on disk. The default replay needs no
compiler. To use this accelerator on Linux/x86-64, build minplus.c in a
private directory, then pass --kernel /absolute/path/to/minplus.so.
"""
from ctypes import CDLL, c_int, c_void_p
from pathlib import Path
import torch


def install(path):
    from particlegan._unified_v20.loss import _UnifiedV20CouplingBase
    if 'avx2' not in Path('/proc/cpuinfo').read_text():
        raise ValueError("CPU acceleration requires AVX2")
    product=CDLL(str(Path(path).resolve(strict=True))).minplus
    product.argtypes=[c_int,c_int,c_void_p,c_void_p,c_void_p]
    product.restype=None
    ref=_UnifiedV20CouplingBase._blocked_floyd_warshall_sym

    @torch.no_grad()
    def distance(graph,block_size=None):
        # Distinct sampled particles plus one batch. Retain the reference
        # transpose even when roundoff makes the input slightly asymmetric.
        n=graph.size(0)
        if (block_size is not None or not 97<=n<=224 or graph.shape!=(n,n)
                or graph.device.type!='cpu' or graph.dtype!=torch.float32
                or not bool((graph>=0).all())):
            return ref(graph,block_size)
        width=(n+31)//32*32
        mat=torch.full((width,width),float('inf'))
        mat[:n,:n].copy_(graph)
        temp=torch.empty_like(mat)
        transpose=torch.empty_like(mat)
        passes=(n-1).bit_length()
        product(width,passes,mat.data_ptr(),temp.data_ptr(),transpose.data_ptr())
        return mat[:n,:n].contiguous()

    for n in (121,128,129,185,190,192,224):
        g=torch.Generator().manual_seed(224+n)
        d=torch.rand((n,n),generator=g)
        if n%2==1:
            d=torch.minimum(d,d.T)
        d.fill_diagonal_(0.)
        d[d>.35]=torch.inf
        expected=ref(d)
        actual=distance(d)
        assert torch.equal(expected.view(torch.int32),actual.view(torch.int32))
    _UnifiedV20CouplingBase._blocked_floyd_warshall_sym=staticmethod(distance)
