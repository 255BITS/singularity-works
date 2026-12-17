"""Independent CPU fits with complete learning curves, using the upstream trainer."""
import argparse
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import multiprocessing
from contextlib import redirect_stdout
import os
import torch
from train import train, NAMES

def run(options):
    name,folder,steps,count,finish=options
    torch.set_num_threads(1)
    torch.use_deterministic_algorithms(True)
    print("starting",name,flush=True)
    with (folder/(name+".log")).open("w",buffering=1) as log,redirect_stdout(log):
        train(name,folder/"selected",steps,count,folder/"snapshots")
    print("completed",name,flush=True)
    if finish:
        import refine, balance
        refine.run((folder.parent,name,refine.STEPS,False))
        balance.run((folder.parent,name))
        print("balanced",name,flush=True)

if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('--out',type=Path,default=Path('target/long_run'))
    ap.add_argument('--steps',type=int,default=2400)
    ap.add_argument('--batch',type=int,default=64)
    ap.add_argument('--jobs',type=int,default=1)
    ap.add_argument('--kernel',type=Path,help="optional bit-equivalent CPU min-plus shared library")
    ap.add_argument('--finish',action='store_true',help='select and refine each completed 6000-step fit')
    order="instinct chord lattice resonance reflex appetite aurora weather gaze charter tendril geode vortex dentition pulse roots rapture bloom vein prospector writhe approval nursery rift".split()
    order.extend("reach grip pull forage fracture swarm gullet eclipse".split())
    assert sorted(order)==sorted(NAMES)
    ap.add_argument('--names',nargs='+',choices=NAMES,default=order)
    args=ap.parse_args()
    if args.finish and (args.steps!=6000 or args.out.name!='long_run'):
        ap.error("--finish needs --steps 6000 and an output directory named long_run")
    args.out.mkdir(exist_ok=True,parents=True)
    os.environ["OMP_NUM_THREADS"]="1"
    if args.kernel is not None:
        from cpu import install
        torch.set_num_threads(1)
        install(args.kernel)
    if args.jobs==1:
        for n in args.names:run((n,args.out,args.steps,args.batch,args.finish))
    else:
        torch.set_num_threads(1)
        with ProcessPoolExecutor(max_workers=args.jobs,mp_context=multiprocessing.get_context("fork")) as pool:
            list(pool.map(run,[(n,args.out,args.steps,args.batch,args.finish) for n in args.names]))
