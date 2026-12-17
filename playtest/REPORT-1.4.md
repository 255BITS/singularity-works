
## Bazzite at 4K

Horizon nightly `2026-12-13-7ec3f5b` ran on the Radeon 760M in a headless Gamescope session. The test used 3,840 × 2,160, 100% resolution, native scaling, dynamic resolution off, a 60 Hz cap and a 59° vertical field of view. Screenshots are from the live renderer. The harness used precise camera headings in these real-time samples. It used the virtual Xbox pad for moving, mining, giving, buying and both decisions.

| Five-second sample | Frames | Mean FPS | 1% low FPS | 99th percentile frame time |
| --- | ---: | ---: | ---: | ---: |
| Copper seam | 301 | 60.17 | 59.36 | 16.793 ms |
| Automatic feeding | 301 | 60.00 | 59.21 | 16.869 ms |
| First drone | 300 | 60.17 | 59.48 | 16.794 ms |
| Ten drones and wild grabs | 300 | 59.98 | 58.75 | 16.887 ms |
| Copper belt | 301 | 60.15 | 59.08 | 16.817 ms |
| Everything | 300 | 60.14 | 58.54 | 16.848 ms |
| Fleet back at the nest | 301 | 60.00 | 59.36 | 16.840 ms |

These are short local render samples. The results exclude encoding and streaming over Steam Link, network conditions, wireless input lag and TV processing. The game was launched through Horizon in a disposable profile. The player's own signed-in session and TV were outside this test.

## Reliability

* 78 native tests passed. The two opt-in utilities for audio mixing and Steam art are skipped by the default test command. The mixer also ran separately on the recording cue sheets.
* The native exhaustion test cleared 16,994 reachable terrain cells while keeping protected terrain intact. The peak save in that test was 23,438 bytes. A separate crowded checkpoint used 46,460 encoded bytes. The budget is 65,536 bytes.
* The island stress run peaked at 4,027 quads. The orbital run peaked at 3,735 and drew a haul of 512 individual block models. The geometry limit is 4,096 quads per submission.
* Other integration runs during development checked quitting with a gift in flight, taking it exactly once after reopening, offering a selected amethyst in place of requested copper, crouching, inventory protection and placing and reclaiming a mined block without earning another hand cut.
* Rust and the offline viewer each reproduced the NumPy reference for 49,152 pairs with a maximum component difference below 0.0000006. The viewer was exercised across 118 model, version and context combinations, including mobile layout and a check for external requests.
* The packaging step confirms that each audited weight file occurs once in WebAssembly and that the mod contains the current source files. The game archive includes a fresh world, activation marker, controller profile, TV options and module. Both archives pass ZIP integrity checks.

## Recordings

The opening is an uncut 80.9-second run with right-stick camera control. The 136.17-second orbital cut combines three play sessions into 18 chapters at original speed. It stops before the decision. Both are actual Horizon exports at 1,920 × 1,080 and 30 frames per second. The opening and space footage use the previous capture build with the same weights. The crowded island footage includes the final cheek paths. All stills in this report use the final release.

The recording build writes event times and sound keys. A separate [Rust mixer](../src/audio.rs) regenerated the mod's sounds from those events. World ambience and the streaming client's audio were outside this capture. The orbital recording reached its cue limit late in the eighth sky. The edit ends that excerpt before the limit and uses a separate take for the ninth. Both H.264/AAC exports passed full audio and video decoding. The release build omits cue recording.

## Reproduction

The [build instructions](../README.md) and [training notes](../training/README.md) describe local checks. The integration scripts use the pinned Horizon control binary and expect a disposable instance named `singularity-qa`. Use a fresh copy of the packaged world with a new name. The scripts write game progress. Keep them separate from personal saves.

Launch each test world with `--control` and the private socket at `$XDG_RUNTIME_DIR/works-lab/works.sock`. Wait for the player to spawn. Run the scripts on the same machine. Keep the working directory at the project root. These examples use two different QA worlds, Ever and Hearth.

```sh
python3 tools/qa/supper_run.py Ever AllClear full --stick
```

For a second run, open Hearth at 4K, run the first command below and save and quit. Reopen the same world for the second command offscreen. Save and quit, reopen at 4K and run the last command.

```sh
python3 tools/qa/hunger_live.py Hearth Ship launch
python3 tools/qa/supper_run.py Hearth Across crossing --stick
python3 tools/qa/hunger_live.py Hearth Final finale
```

The scripts read the game's own checkpoints, inventory and terrain, and drive the ordinary controls. They do not grant items, change balances or skip milestones. The recorded input files show actions for review. World ticks and camera timing can differ between launches, so the test checks state transitions instead of expecting identical frames.

[Earlier 1.3 playtest](REPORT-1.3.md) · [Earlier measurements](results-1.3.json)
