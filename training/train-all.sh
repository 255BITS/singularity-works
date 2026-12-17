#!/bin/bash
# One CPU worker by default. Each model has its own training and evaluation streams.
set -euo pipefail
cd "$(dirname "$0")/.."
export OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
mkdir -p target/training
out=target/short
if [[ $# -gt 0 ]]; then
    if [[ $# != 2 || $1 != --out ]]; then
        echo "Usage: $0 [--out DIRECTORY]" >&2
        exit 2
    fi
    out=$2
fi
python -u training/train.py --out "$out" | tee target/training/training.log
python training/verify.py --models "$out"
python training/holdout.py --models "$out"
