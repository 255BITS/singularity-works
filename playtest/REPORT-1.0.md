# Singularity Works playtest

Testing took place on December 15–16, 2026. Live measurements came from the Bazzite host using an AMD Radeon 760M with RADV and Horizon `nightly-2026-12-13-7ec3f5b`. The controller tests used Horizon's virtual Xbox inputs through a private control socket on a disposable instance. The regular shortcut has no control arguments. The scripts read checkpoints and used controller presses to earn every item and upgrade.

## Playing on the TV

The desktop entry and Steam shortcut point to the same launch script. Its own launch on Bazzite produced a 3,840 × 2,160 screenshot of the one-block starting world. An orderly close left both checkpoints at zero strikes, zero feeds, zero stars and tier zero. The final update only replaced the package, preserving the two player files byte for byte. The original Horizon instance remained selected.

The test used a separate Gamescope display. It did not change the focused TV app. These are measurements of local rendering. A physical controller, Steam Link latency, the encoded stream resolution and TV audio were not measured in the mod test.

![Opening screenshot from the installed shortcut](arrival.jpg)

## Normally paced 4K runs

All runs used native resolution, frame generation off, a 60 Hz cap, GUI scale 7 and a 59° vertical FOV. Frame times are from Horizon. The main campaign measurement includes startup and captures.

| Run | Frames | Average FPS | 95th percentile | 99th percentile |
| --- | ---: | ---: | ---: | ---: |
| First complete 10-tier campaign | 47,498 | 59.72 | 16.74 ms | 16.80 ms |
| Revised star garden, including play, menus and recovery checks | 47,631 | 59.91 | 16.73 ms | 16.76 ms |
| Final release, 40-star save over 20 seconds | 1,201 | 60.00 | 16.73 ms | 16.75 ms |

The initial campaign reached the Singularity with 987 manual strikes, 40 meals, 17 freight orders, 15 surveys and 20 circuits. All five inventions persisted. The player could accept Pip's recommendation or move to the alternative. In one follow-up test Pip recommended Pulse bit, the controller chose Twin rotors and the save recorded that second option.

After a reload the next version grew a 40-star halo around Pip. The controller session was reconnected at star 33 while the game stayed open. At the last star the save showed 2,331 strikes and 4,124 drone cycles. The price exponent was 20 + 40 = 60 and the yield exponent was 30. The field guide displayed the exact base payout of 2⁹⁰ or 1,237,940,039,285,380,274,899,124,224 credits.

![Pip at forty stars](garden-40.jpg)

## Final package

The official launcher imported the archive into a clean, isolated profile on Bazzite. Its untouched world, mod and settings went into the disposable test instance. A second full controller run used Horizon’s fixed export clock at 20 simulation steps per second. These frame numbers measure game time. They are separate from the native 4K rendering measurements above.

| Milestone | Simulation frame | Manual strikes | Drone cycles |
| --- | ---: | ---: | ---: |
| The Singularity | 15,455 | 988 | 1,331 |
| Last star | 30,105 | 2,434 | 3,944 |

The run included 40 meals, 37 fulfilled cravings, 17 orders, 15 surveys, five invention choices and 20 correct circuits with zero misses. A normally paced 4K restart restored all 40 stars. In a separate test, holding RT for 1.62 seconds through a workshop purchase left the strike count at 51 until the next press made it 52.

For a sound check, a private ALSA output captured 44.1 kHz stereo float samples with music and ambience turned off. Silence registered zero. The peak levels were 0.040 for mining, 0.078 for a sale, 0.110 for a drill upgrade and 0.092 for a meal, where 1.0 is full scale. This sample contained no clipping.

The Rust suite passed all 18 tests, including eight simulated campaigns. Its densest test scene used 3,760 of the 4,096 available quads. The optional artwork renderer was run separately. The inference checks compared five outputs per generator with the training references. The [training notes](../training/README.md) include results on eight unseen sample sets per network.

[Machine-readable results](results.json) · [First meal](first-meal.jpg) · [All inventions](inventions.jpg) · [Final payout](e90.jpg)

## Play and recovery checks

- A correct first circuit paid 16 credits at drill level 1. An incorrect second circuit left 34 credits and the same cargo, showed the worked doubling sequence and paid 16 more on a correct retry.
- In the Growth Lab, doubling six times gave 64 and adding one six times gave 7. Tripling twelve times gave 531,441 and adding two twelve times gave 25. The field guide returned to the correct tool.
- Holding RT sent the survey scout. Walking to the west beacon with the left stick earned the larger reward and counted as two signals with Long legs. LT recalled the player to the dock.
- In the test world a fall below the island returned the player to the dock with the same cargo. Pause held the active tick and drone counts fixed. Resume advanced both again.
- Loading a copy with a truncated newer checkpoint recovered the older one. The new valid pair resumed at tier ten with 40 meals. Loading a different copy with two truncated checkpoints showed the recovery screen. Both file hashes stayed unchanged through exit. The same world seed without the marker produced no campaign checkpoints.
- The first campaign, revised postgame and gameplay clips were captured during development. The release includes a later fix that requires releasing RT between confirming a workshop and mining again.

[Worked hint](hint.jpg) · [Invention choice](choice.jpg) · [Walking survey](beacon.jpg) · [Number key](readout.jpg) · [Recovered save](fallback.jpg) · [Protected save](guard.jpg)

## Reproducing the checks

Run `./build.sh` from the project root after installing the pinned toolchain in the main guide. The script includes the package check. For the Rust tests this machine used `CARGO_PROFILE_DEV_DEBUG=0 cargo +1.99.1 test --lib`. The local ZIP links in the main guide become available after running `python tools/release.py`. If the 4K screenshot and gameplay clip are present in `dist/`, packaging adds their digests as well.

The [generator chart](../training/patterns.png) shows every learned prior particle evaluated once per model. The [fifth field guide page](readout.jpg) shows how the credit abbreviations relate to powers of ten.

Use a separate launcher instance called `singularity-qa` with the mod and a fresh copy of the game world. The test tools expect the pinned release in the launcher's Linux version directory. Create a private directory `$XDG_RUNTIME_DIR/works-lab` with mode 700. Run the QA instance with `--control` and `--control-socket` pointing at `$XDG_RUNTIME_DIR/works-lab/works.sock`. Never point test tools at a personal save.

- `python3 tools/qa/controller.py RunLab` reads the two test checkpoints and drives triggers and bumpers through tier ten. It assumes RunLab is open and the game is on Mine.
- `python3 tools/qa/garden.py RunLab` buys every remaining star. Both scripts use the running game's ordinary clock.
- With `--offscreen` and a supported local FFmpeg encoder, `python3 tools/qa/full_run.py RunLab TestAll` uses export steps for a fast deterministic functional test. The generated low-resolution movie is only a record of button handling and simulation, unsuitable for benchmarking.
- `python3 tools/qa/clip.py RunLab Intro arrival` records the opening on a fresh save. The branch take needs a tier-one world with all requirements met and credits in hand. The garden take requires tier ten. The 54-second preview combines three silent 1920 × 1080 captures at 30 fps. It has chapters at 0, 25.1 and 37.33 seconds.
