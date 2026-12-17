# Singularity Works 1.2 · The Cut

Tested on December 16, 2026 on Bazzite with Horizon `nightly-2026-12-13-7ec3f5b`, Gamescope and an AMD Radeon 760M using RADV. The tests used disposable copies of the game on a private display. The controller was Horizon's virtual Xbox pad. The Steam shortcut opens the normal single-player world without a test socket.

[Time-lapse of the island](../dist/Singularity-Works-1.2.0-Timelapse.mp4) · [Mining and a first drone](../dist/Singularity-Works-1.2.0-Quarry.mp4) · [Cave run](../dist/Singularity-Works-1.2.0-Cave.mp4) · [Uncut strip](../dist/Singularity-Works-1.2.0-Strip.mp4) · [4K frame](../dist/Singularity-Works-1.2.0-4K.png) · [Results](results.json)

![First drone at work](strip.jpg)

## What changed in the world

A held trigger broke two copper blocks and one quartz block. Horizon's block reader found air in the three positions. The hold contained eight copper and four quartz. Digging three more deposits, selling and buying the first drone left two credits. In the lamp test the pick turned coal into three lamps. Placing one filled the hole with a real sea lantern and left two lamps in stock.

![Check the hold before selling](hold.jpg)

A second run used only the sticks, bumper buttons and triggers to walk down to Y 90. A block on the right shoulder had trapped the player in an earlier pass. Moving the block into the wall cleared all three lanes at the entrance. The player mined a glowcap and diamond ore, sold four copper and sixteen prism for twenty credits, spent eight on the drill and caught Pip's heart. [Recorded cave run](CavePad-blocks.json) · [Installed build replay](FinalPrism-blocks.json)

In the [recorded 5 × 5 cut](StripFilm-blocks.json) the crew had already removed 40 blocks elsewhere or along the edge before the mark. A controller recall stopped the crew. The player built a lamp in the opening and marked the ground beside it. The client showed 422 solid blocks when the crew started the marked cut and 41 at the end. **381 blocks disappeared.** The entire floor of 25 bedrock blocks survived, as did the lamp and its 15 underlying blocks. There were no extra credits, ore, supplies or flights after another 8.2 seconds.

The [installed build replay](FinalMark-blocks.json) recalled the crew one block earlier. Its marked strip went from 423 to 41 solids, a difference of 382. Each replay compares the exact cells present at the time of marking against the final coordinates. The fleet stops paying when the last shipment is settled.

![The column underneath a lamp after strip mining](trench.jpg)

## What survives quitting

A 4K run on the release candidate stopped with a recalled drone bringing four blocks back and three completed trips. Its checkpoint already contained six manual breaks and sixteen drone cuts. Reopening the world delivered the cargo once. A second reopening left the same four trips, inventory, credits, building supplies and excavation mask. A check inside the tunnel still found air.

| Saved moment | Trips | Credits | Copper | Stone | Planks | In flight |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Returning | 3 | 14 | 0 | 0 | 18 | 4 |
| Reopened | 4 | 17 | 2 | 1 | 23 | 0 |
| Reopened again | 4 | 17 | 2 | 1 | 23 | 0 |

The game checks each target against the integrated server before accepting a cut. A successful cut changes that actual world cell to air. The save records the removed cell and puts its index on the drone until it unloads. A separate native test verified that a simultaneous pick swing and drone claim cannot award the same deposit twice.

## An entire mountain

![The same island seen from the same camera before and after the full run](vanished.jpg)

The full-island test ran the installed 1.2 build in a copy of a completed 1.1 world. The test used a view-only camera. The player stood at the dock while ten drones chose their own targets. A scan of 66,640 in-bounds positions found **18,173 solid blocks**. For each column the test counted exposed material down to the first permanent structure. This gave a target of **17,022 removable blocks**. The calculation used Horizon's live block list independently of the fleet's target selector.

| Material | Count removed |
| --- | ---: |
| Copper | 478 |
| Quartz | 170 |
| Amethyst | 536 |
| Diamond prism | 435 |
| Native gold | 8 |
| Coal and glowcaps | 461 |
| Bluewood stems and canopies | 334 |
| Stone, deep slate, calcite, granite, moss and earth | 14,600 |

The fleet had stopped by 66 min 4 s of game time. It returned 4,523 times. Pip ate 904 shipments. **1,151 blocks remained**, including 72 natural blocks under the reinforced landing. The final client coordinates exactly matched the original protected set. The excavation mask independently matched every missing cell. An additional 30 seconds brought no income or transfers. After quitting and restarting, Horizon still contained the same 1,151 blocks. Three hits at the dock produced 34,359,738,368 ore without increasing drone trips or cuts.

Two details surfaced during the long run. A held export can pause between the server recording a cut and the client receiving it. Each pending cell had to be on the manifest and visibly gone within the next recorded second. The second issue was a support naturally changing from chiseled copper to exposed copper after nearly an hour of game time. The final build uses waxed supports to keep them consistent on reload. The test checks the material of every surviving block. [Read the measurements](HollowCut-counts.json).

## Native 4K measurements

The 16:9 preset uses a 60 Hz cap, native 3840 × 2160, no frame generation, GUI scale 7 and 59° vertical field of view. The table measures host frame times. A physical Xbox controller, Steam Link encoding, Wi-Fi, television latency and speaker output were outside these measurements.

| Scene | Frames | Mean fps | 95th percentile | 99th percentile | Slowest |
| --- | ---: | ---: | ---: | ---: | ---: |
| First drone, before support change | 901 | 60.00 | 16.76 ms | 16.79 ms | 17.01 ms |
| Ten drones, before support change | 1,500 | 60.00 | 16.72 ms | 16.76 ms | 16.84 ms |
| Ten drones, installed release | 1,500 | 60.00 | 16.73 ms | 16.76 ms | 16.83 ms |

The final 25-second run opened an earned 1.1 save with ten drones and 40 stars. The cut count rose from 94 to 224. The fleet unloaded 30 times and Pip took six shipments. The captures and benchmarks were separate. In an earlier development run taking screenshots during measurement, the mean was 59.00 fps and the worst frame was 346.94 ms. A separate idle sample ran at 30 fps. Active movement sampled 60 fps. [Measurement data](results.json) includes those earlier results.

## Progression and safeguards

The first full campaign on the 1.2 release candidate started on a fresh copper face. Two controller-mined blocks paid for the first drill. The controller reached the Singularity after 9,899 simulation ticks. At tick 15,263 it had purchased all 40 stars, made 809 strikes, served 40 meals, filled 17 orders, completed 15 surveys and recorded 661 drone deliveries. It unlocked all five inventions and reached a base payout of 2⁹⁰. The fixed export clock advanced twenty simulation ticks per game second. This was a progression test with a small diagnostic export.

A second complete run used the pristine world and module from the final ZIP imported with Horizon's official launcher. This run relied on the world's own seed. It reached workshop ten at tick 10,027 and the 40th star at tick 15,953. There were 876 strikes, 40 meals, 20 solved circuits, 17 filled orders, 15 surveys and 695 deliveries. The player reached the same 2⁹⁰ base payout and missed no puzzle answers.

All **50 Rust tests passed**. Two optional utilities generate art and mix recorded cues. The native automatic mining test compared every position to an independently calculated top-down result, found eight gold deposits and checked that the dock could still produce ore after the last shipment. The quarry cameras used at most 3,948 of Horizon's 4,096 custom quads in the stress test. A large checkpoint with 2,000 builds used 33,075 bytes within the 65,536-byte limit.

An independent offline build with a clean target directory and the pinned SDK passed the same 50 tests and the Horizon mod checker. Its WebAssembly hash differed from the installation build. The archive entries other than WebAssembly and its checksum were identical and all twenty embedded weight files matched. Use the [published artifact checksums](../dist/SHA256SUMS) to compare downloaded files.

The release packer matched all 20 embedded generator files to their model metadata and to the [independent evaluation](../training/audit.json). It verified the WebAssembly checksum, current Rust sources and absence of studio recording code. Horizon's launcher imported the game ZIP into a separate clean directory. The mod files in the installed instance, the imported archive and the test instance matched byte for byte.

## How to repeat the tests

Use a disposable instance named `singularity-qa` and the pinned build. The controller helpers in [tools/qa](../tools/qa/) expect a local control socket at `$XDG_RUNTIME_DIR/works-lab/works.sock`. Create the parent directory with private permissions. For fixed-clock tests launch the client with `--control`, `--control-socket` pointing to that socket, and `--offscreen`. Use a new world and unique export name per scene. The controls earn the ore and upgrades. The opening and fleet shots set a repeatable crosshair heading. The cave test turns using only the right stick.

| Command | Starting point |
| --- | --- |
| `cargo +1.99.1 test --locked --lib` | Built project on the development machine |
| `python3 -B tools/qa/ore_run.py NewWorld FirstRun opening` | New quarry |
| `python3 -B tools/qa/ore_run.py CaveWorld PrismRun cave --film` | New quarry, 1080p30 fixed clock |
| `python3 -B tools/qa/full_run.py Campaign GameRun --snapshots` | New quarry through all 40 stars |
| `python3 -B tools/qa/ore_run.py FleetWorld CrewRun fleet` | Ten-drone save arriving at an intact quarry |
| `python3 -B tools/qa/island_run.py OldWorld Mountain --shot 8` | Copy of a completed pre-quarry campaign, started as the world opens |

After the full-island test, quit, reopen the same test world and run `python3 -B tools/qa/island_run.py OldWorld Mountain --resume` to read all the remaining cells and hit the dock block.

For the time-lapse only, set the test client's GUI scale to 1. The view-only camera records the same world while the player stands at the dock. One frame represents twenty simulation ticks. The script writes a JSON record next to the control socket and a silent export in the test instance. Run `python3 -B tools/qa/timelapse.py path/to/video.mp4 path/to/Mountain-counts.json out.mp4` with NumPy, FFmpeg with libass and Lato. The edit crops the outer test interface, samples at 90× speed with a three-frame weighted exposure and uses the last recorded counts for its captions. The original stereo score uses the game's Chord and Pulse generators with the actual cut and shipment counts.

The three normal-speed videos use 1920 × 1080 exports. For these recordings only, `SW_STUDIO_CUES=1 ./build.sh` records a sound cue sheet. The ignored mixer test recreates the game's sounds from those exact events. [cut.py](../tools/qa/cut.py) edits the first drone and fleet takes by chapter. The earlier opening and marked footage predates the expanded Sell list and widened cave entrance. The cave film shows both updates. Unset the recording variable and rebuild before packaging.

[1.1 test report](REPORT-1.1.md) · [1.0 test report](REPORT-1.0.md)

