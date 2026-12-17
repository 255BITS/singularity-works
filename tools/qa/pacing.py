"""Measure five Rig paths at two decision speeds without touching a player's world."""
import json
import os
from pathlib import Path
import shutil
import statistics
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def measure():
    # The original src, SDK, release package and Cargo target stay unchanged.
    with tempfile.TemporaryDirectory(prefix='works-pace-') as tmp:
        root = Path(tmp)
        for file in ['Cargo.toml', 'Cargo.lock']:
            shutil.copyfile(ROOT / file, root / file)
        for folder in ['models', '.horizon']:
            (root / folder).symlink_to(ROOT / folder, target_is_directory=True)
        shutil.copytree(ROOT / 'src', root / 'src')
        shutil.copyfile(Path(__file__).with_suffix('.rs.in'), root / 'pacing.rs')
        with (root / 'src/quarry_tests.rs').open('a') as out:
            out.write('\ninclude!("../pacing.rs");\n')
        env = os.environ.copy()
        env.pop('SW_STUDIO_CUES', None)
        env['CARGO_TARGET_DIR'] = str(root / 'target')
        env.setdefault('CARGO_PROFILE_DEV_DEBUG', '0')
        env.setdefault('CARGO_BUILD_JOBS', '2')
        data = subprocess.run(
            ['cargo', '+1.99.1', 'test', '--offline', '--locked', '--lib',
             'quarry_tests::chip_paths', '--', '--exact', '--nocapture'],
            cwd=root, env=env, text=True, stdout=subprocess.PIPE)
        if data.returncode:
            print(data.stdout[-1500:], file=sys.stderr)
            data.check_returncode()
        return [json.loads(line[6:]) for line in data.stdout.splitlines()
                if line.startswith('PACER ')]


def report(rows):
    assert len(rows) == 2 * 5 * 12, len(rows)
    assert len({(r['interval'], r['path'], r['seed']) for r in rows}) == len(rows)
    out = {}
    for interval in (10, 60):
        by_path = {}
        for name in sorted({r['path'] for r in rows}):
            sample = [r for r in rows if r['path'] == name and r['interval'] == interval]
            assert sorted(r['seed'] for r in sample) == list(range(12))
            by_path[name] = {
                'completed': len(sample),
                'first_unload_s': statistics.median(r['first_unload'] for r in sample) / 20,
                'second_drone_s': statistics.median(r['second_drone'] for r in sample) / 20,
                'workshops_s': [statistics.median(ticks) / 20
                                for ticks in zip(*(r['workshops'] for r in sample))],
                'last_workshop_range_s': [f(r['workshops'][-1] for r in sample) / 20
                                          for f in (min, max)],
                'median_cuts': statistics.median(r['cuts'] for r in sample),
                'median_trips': statistics.median(r['trips'] for r in sample),
            }
        out[str(interval / 20)] = by_path
    return {'seconds_between_decisions': out, 'runs': rows}


if __name__ == '__main__':
    print(json.dumps(report(measure()), indent=2))
