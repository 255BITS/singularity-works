# Singularity Works 1.1.0 playtest

Tested December 16, 2026 on Bazzite with an AMD Radeon 760M, RADV, Gamescope and Horizon `nightly-2026-12-13-7ec3f5b`. Input came from Horizon’s virtual Xbox controller in a private single-player instance. The TV preset uses 3840 × 2160 native rendering, 60 Hz, GUI scale 7, 59° vertical field of view and no frame generation.

The measurements cover host rendering. Steam Link encoding, Wi-Fi, the television, physical controller latency and speaker output were outside the test. The normal shortcut starts the game without a test socket.

[24 seconds of reactions](../dist/Singularity-Works-1.1.0-Reaction.mp4) · [Two minutes of controller play](../dist/Singularity-Works-1.1.0-Gameplay.mp4) · [4K frame](../dist/Singularity-Works-1.1.0-4K.png) · [Raw results](results-1.1.json)

![At full size, the block wears a second mask](peek.jpg)

## Normally paced play

| 4K scene | Seconds | Frames | Mean fps | 95th percentile | 99th percentile | Slowest frame |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Lift and screenshots | 30.0 | 1,784 | 59.44 | 16.73 ms | 16.75 ms | 130.45 ms |
| 40 stars, repeated reactions | 35.0 | 2,101 | 60.00 | 16.76 ms | 16.78 ms | 16.82 ms |
| Reload and repeat reactions | 24.0 | 1,441 | 60.00 | 16.71 ms | 16.76 ms | 16.80 ms |
| Lift without captures | 45.0 | 2,690 | 59.77 | 16.74 ms | 16.77 ms | 79.49 ms |

The first lift test included several 4K screenshot requests and one 130 ms frame. The run without captures completed all six gates, including all five reflections, then turned 16,384 sparks into 32,768 and cashed the returning heart on a full drill. It averaged 59.77 fps and had a 79.49 ms worst frame. After the first full-size reaction benchmark finished, the remote test connection closed unexpectedly. The temporary Gamescope display ended, the checkpoint reopened at the dock, and a second benchmark completed with an orderly quit. Neither session used the TV display.

![Amber is safe, or pulse before crossing the eye](eye.jpg)

## From an old save to a working lift

A throwaway copy of 1.0 earned 14 credits, bought the first drill, fed Pip once and saved with six credits and 12 strikes. Loading that file in 1.1 preserved every field except advancing play time. On the new floor a controller collected amber, pulsed through the eye and collected amber again. Power went through 1, 2, 8 and 16. After quitting and reopening the world the player resumed at the third gate, still carrying all 16 sparks. Sending the charge to the forge paid 16 × 2 = 32 credits, leaving 38.

![The same charge has two different uses](fork.jpg)

## Complete campaign

The official launcher imported the public ZIP into an isolated data directory. Its clean world, four presets and checked module were then used for the final QA run. The script bought every upgrade with earned currency, selected inventions, shipped orders and tuned circuits with ordinary controller inputs. It checked the results in the game’s own checkpoint files.

The campaign used a 320 × 180 diagnostic export clock, one frame per simulation tick at 20 Hz. The numbers below represent simulated playing time. They do not measure rendering performance or typical completion time for a new player.

| Milestone | Simulation ticks | Simulated time | Strikes |
| --- | ---: | ---: | ---: |
| Singularity | 11,596 | 9 min 40 s | 577 |
| Fortieth star | 24,144 | 20 min 7 s | 1,788 |

The world finished with 40 meals, 36 matched cravings, 17 orders, 15 surveys, 20 correct circuits, five permanent inventions and 2,757 drone cycles. The drill reached 2³⁰, the market reached 2⁶⁰ and the base value per hit was 2⁹⁰. All progression came from controller actions. The test did not edit a checkpoint to award resources.

## Twelve returns from below

After the campaign the controller followed the gates on the same save. Twelve perfect dives recovered all eleven recordings. With six gates, three extra doublings for eye steals, five wave reflections and one last doubling for Pip, the best run reached 2¹⁵ or 32,768 base hits. The living core appeared on return eleven. Choosing the forge on return twelve changed the block again and kept all the recordings.

Across 8,082 fixed-clock ticks these returns included 36 successful steals and 67 diverted drone loads. A separate tier-four exercise tested the hunger sequence 2, 4, 6, 5, 4, 3 and verified the losses stopped after cooling. Every fifth trip is protected, and the native regression test verifies that neither cargo already in storage nor wallet balances drop on a diversion.

![A meal at full size](heart.jpg)

## Code, models and media

- The native suite passed 38 tests. Two asset-building utilities are excluded from the normal suite. The cue mixer was run separately on the recorded takes. The tests cover every tier, both exits, movement, jumping, failed timing, purchases, checkpoint corruption, currency limits, 1.0 migration and collecting the recordings out of order.
- Peak mesh samples used 3,606 ordinary surface quads, 3,905 during intense reactions and 3,398 in the lift, against a 4,096-quad budget. A projection test checks the mask through every tier at the home camera.
- All 18 generator files passed hash and reference-output checks. The archive check found one copy of each set of weights in the compiled WebAssembly. See the [training report](../training/README.md) for distributional measurements and full curves.
- The [gameplay video](../dist/Singularity-Works-1.1.0-Gameplay.mp4) includes the opening, a permanent choice, an intermediate meal, a complete six-gate run and the last mask. Takes use earned milestones from a separate campaign. The film plays at 1080p30 and contains chapter markers. Horizon exports silent frames. A capture-only build recorded event times and note keys. The native mixer used the same synthesis code to reconstruct those events. The release check rejects capture-enabled modules. Both final H.264 videos and their AAC audio streams were decoded from beginning to end.

## Repeating the tests

Use a disposable instance named `singularity-qa` on the pinned Horizon version. The controller paths in [controller.py](../tools/qa/controller.py) use the private socket at `$XDG_RUNTIME_DIR/works-lab/works.sock`. For fixed-clock play add `--offscreen`, `--control` and `--control-socket` with that socket to the test client. Keep the normal personal world separate. Use a new export name for each run.

```sh
cargo +1.99.1 test --locked --lib
python3 -B tools/qa/full_run.py Singularity Campaign --snapshots
python3 -B tools/qa/below_run.py Singularity Tapes archive
```

To test the opening controls in a short take, use `below_run.py` with a separate fresh world and the scene `first`. The `toll` scene expects a world with a drone and access to the lift. Only a test build compiled with `SW_STUDIO_CUES=1 ./build.sh` records a cue sheet. Use `--film` to record 1080p takes. The ignored Rust mixer reads a sheet using `SW_CUES=path/to/Take.cues cargo +1.99.1 test --lib audio::mix_studio_take -- --ignored`. [cut.py](../tools/qa/cut.py) combines those takes and their audio. Unset the capture variable and rebuild before making a release.

[Previous test report](REPORT-1.0.md) · [Previous measurements](results-1.0.json)
