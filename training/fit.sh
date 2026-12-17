#!/bin/bash
# Replay model selection without changing the game.
set -euo pipefail
cd "$(dirname "$0")/.."
export OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
out="${1:-target/retrained}"
jobs="${JOBS:-1}"
if [[ -e "$out" ]]; then
    echo "Choose an unused directory for the training run." >&2
    exit 1
fi
mkdir -p "$out"
opts=()
if [[ ${AVX2:-0} == 1 ]]; then
    cc -O3 -mavx2 -ffp-contract=off -fPIC -shared training/minplus.c -o "$out/minplus.so"
    opts+=(--kernel "$out/minplus.so")
fi
python -Bu training/long_run.py --jobs "$jobs" --out "$out/long_run" --steps 6000 --batch 96 "${opts[@]}"
python -Bu training/refine.py --root "$out" --jobs "$jobs"
python -Bu training/balance.py --root "$out" --jobs "$jobs"
python -Bu training/converge.py --root "$out" --jobs "$jobs"
python -Bu training/verify.py --models "$out/final" --reference "$out/references"
python -Bu training/holdout.py --models "$out/final"
python -Bu training/audit.py --root "$out"
echo "Models in $out/final. See $out/audit.json for selection and held-out errors."
