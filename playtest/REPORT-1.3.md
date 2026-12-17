# Singularity Works 1.3 · First Flight

A fresh workshop reached both endings using a virtual Xbox controller on Bazzite. The operator dug 18 natural blocks by hand. After the first drone, every remaining meal, order and sale was automated. The operator still chose investments, bought the upgrades, steered the fleet and chose the endings.

[Gameplay preview](../dist/Singularity-Works-1.3.0-Launch.mp4) · [Raw campaign observations](factory.json) · [Version and timing data](results.json) · [Previous test report](REPORT-1.2.md)

## Start at the copper seam

The [first flight](../dist/Singularity-Works-1.3.0-First-Flight.mp4) starts in the quarry. The test held RT and moved the right stick to eight different angles around the seam. The controller test checked the actual block volume before and after, with one fewer block per counted cut.

![The pick after four breaks](new-pick.jpg)

| Checkpoint | Result |
| --- | --- |
| Before the plans | Buying a drone failed safely. No ore or credits spent. |
| After 18 cuts | Ten mineral deposits yielded 40 units of ore. Eight other blocks also counted toward the plans. |
| Bought Drone 01 | The on-site purchase traded 22 ore at one credit each. Eighteen units stayed in the hold. |
| Two blocks cut | Two real holes and two blocks aboard. Credits were still zero. |
| First unload | Four blocks gone, one trip, eight credits. The player kept their 18 ore. |
| After the fourth trip | Sixteen drone cuts, two meals, 32 credits. Rotors, Crusher and Steward installed. |

![The first working drone](first-cut.jpg)

In a separate [cave run](../dist/Singularity-Works-1.3.0-Twin-Hold.mp4) the controller followed the sensor, found amethyst behind the seam, took the stairs to Y 90 and dug a prism. With all four mineral types discovered by hand, the first drone carried **eight** real blocks. Its first return was worth 11 credits plus two ore. [Block observations](twin-hold.json)

![All four hand samples](four-samples.jpg)

## Where the first chips go

Spend a chip on the Seam pick if you want to keep digging. For an automated start, put one rank each into Rotors, Crusher and Steward. A second rank in Rotors gave the quickest median time to a second drone at both decision speeds.

The [pacing test](../tools/qa/pacing.rs.in) compared five purchase orders across twelve seeds. For each seed it stopped swinging the pick after the same 16 natural blocks, bought Drone 01 and waited for the first delivery. From there it bought equipment and workshops whenever the budget allowed. It never gave a command to sell, feed, ship an order or start a side activity. All **120 runs** reached workshop ten and fed Pip 40 times. Every first delivery arrived after 7.25 seconds.

The table shows median simulation seconds since the first drone launched. The two columns for each milestone compare decisions every half second and every three seconds.

| First investment | Drone 02 · 0.5 s | Drone 02 · 3 s | Workshop 10 · 0.5 s | Workshop 10 · 3 s |
| --- | ---: | ---: | ---: | ---: |
| One rank each, then Rotors II | 49 | 55 | 163 | 270 |
| One rank each, then Crusher II | 54 | 57 | 170 | 271 |
| One rank each, then Steward II | 67 | 73 | 193 | 292 |
| Seam pick I before launch | 66 | 66 | 181 | 280 |
| Seam pick II before launch | 88 | 91 | 220 | 307 |

These are in-memory economy tests. They skip menu navigation and travel, and they intentionally leave the upgraded pick unused after launch. The numbers measure how quickly the fleet can take over even after you spend all three starting chips on the pick. They exclude the extra deliveries you can double by mining alongside it. The separate controller run below includes navigation and the orbital trips.

The [measurements](pacing.json) include every run in 20 Hz ticks and a summary in seconds. With the pinned SDK and native dependencies already cached, run `python3 -B tools/qa/pacing.py` from the project root to print the report. The driver builds its own temporary test crate, leaving the installed game and saves alone.

## Nine skies

The automated factory playthrough used the release module on one unedited test world. It bought 30 drill levels, 20 price levels, all ten drones, all eight Rig ranks and the ten workshops. It fed Pip 40 meals, shipped 21 orders and used zero circuits, surveys or dives. At the tenth workshop the run had reached 429.1 seconds on the simulation clock. Both outcomes and the trip home took 703.7 seconds in total. The entire run comprised 14,074 frames and 14,074 simulation ticks. It used a test driver that already knew the controls and costs.

![The arrival at Little Blue](little-blue.jpg)

| Workshop | First available area | Fleet | Value at the end of that area |
| --- | --- | ---: | ---: |
| 2 | The copper belt | 2 | 2¹⁰ |
| 4 | Honeycomb moon | 4 | 2²⁰ |
| 6 | Little blue | 6 | 2³⁰ |
| 8 | The ringmaker | 8 | 2⁴⁰ |
| 10 | Sunday system | 10 | 2⁵⁰ |
| 10 | Binary nursery | 10 | 2⁶⁰ |
| 10 | Pinwheel | 10 | 2⁷⁰ |
| 10 | The deep field | 10 | 2⁸⁰ |
| 10 | Everything | 10 | 2⁹⁰ |

The fleet physically changed the level in every area. The test counted 1,024 visible blocks on arrival and a single seed on departure. The tenth launch harvested 512. The nine areas supplied 9,207 real excavation sites. Production uses integer powers of two to represent the larger scales. Each move to a new sky changes how much a single block represents.

![The fleet takes a whole planet](sunday.jpg)

On each departure the test compared the entire home quarry record, including all ten aircraft when available, to its pre-flight value. Nothing changed while the fleet was in space. The first ending removed the final seed. Replaying the choice restored that single block and the other ending removed it once more. The record retained both outcomes and all nine keepsakes. On landing, the quarry resumed from 1,515 drone cuts and reached 1,529 by the next recorded checkpoint.

A separate [Little Blue controller take](../dist/Singularity-Works-1.3.0-Little-Blue.mp4) switched bonuses between trips, saved the last whale and caught all ten returns. Pip's Approval model gave a second bonus on every delivery. At later scales the feedback also incorporates the previous predicted choice. [Model tests and plots](../training/README.md) cover all 24 generators.

![The later faces rate each other](pinwheel.jpg)

## Saves and controller checks

- On a copy of a 1.2 workshop, held RT across the switch to B. The new quarry had zero damage. The operator dug two copper blocks and one quartz block. After Save and Quit and restart, all three holes and the 12 ore persisted. The operator held RT across the switch back to A. The test compared every saved gameplay field except the running clock and current location, plus the actual three face blocks. They matched. The existing balance bought the copper mill.
- A separate restart used Horizon's level save alone to resume a factory and its dug-out seam. Another test exited during a 128-block orbital flight with 33 blocks cut. On re-entry the same crew completed that flight once. The count reached 255 removed blocks and 256 units. The 585 home cuts, six drones and collected keepsakes were intact.
- The official launcher imported the game ZIP in an isolated data directory. Its unmodified world, with commands disabled, passed a normal-clock first-flight test at native 4K. Two deliveries later, LT and RT reached the Rig menu with five chips. The upgrade on the play instance changed only the module. The verified archive and all 25 original save files matched after installation.

## Native 4K

Measurements came from Horizon's own benchmark on Bazzite, Radeon 760M, a private headless Gamescope display, 3840 × 2160 with 100% rendering scale and a 60 Hz cap. The controller was Horizon's virtual Xbox device. These samples exclude Steam Link encoding, network latency, physical controller feel and TV post-processing. The launch and campaign clips were separate fixed-clock exports.

| Scene | Sample | Frames | Mean FPS | 1% low FPS | 99th percentile frame time |
| --- | ---: | ---: | ---: | ---: | ---: |
| First drone, copper face | 15 s | 901 | 60.0 | 59.63 | 16.75 ms |
| Little Blue, six drones | 17 s | 1,021 | 60.0 | 59.68 | 16.73 ms |
| Everything, ten drones | 33 s | 1,981 | 60.0 | 59.68 | 16.74 ms |
| Final 512-block return and gate | 11 s | 661 | 60.0 | 59.59 | 16.74 ms |

[Little Blue at 4K](../dist/Singularity-Works-1.3.0-4K.png) · [The last sky at 4K](../dist/Singularity-Works-1.3.0-Everything.png)

The suite passed 66 Rust tests. The two ignored targets are optional renderers for the game artwork and the audio mix. Worst observed mesh counts were 3,573 at the dock, 3,948 in the quarry and 4,015 in orbit, within the 4,096-quad limit. The test with a completely dug quarry and 2,000 placed blocks encoded a 33,075-byte state before the checksum envelope.

## Letting the fleet finish the job

[The last shift](../dist/Singularity-Works-1.3.0-Last-Shift.mp4) follows the same controller world after both endings. It starts with 1,762 completed drone cuts, 18 hand cuts and 459 completed deliveries. The machines continued working between the landing and the first frame. The camera observes the island from above. The player stays at the dock. All ten drones use the earned upgrades. The on-screen counter uses actual samples from the [excavation record](last-shift.json).

The test first identified all exposed columns and their protected floors in the loaded world. The fleet excavated all 15,242 reachable blocks that remained, including 414 copper deposits, 151 quartz, 458 amethyst and 364 prism. Seven remaining gold blocks brought the total to eight. The test compared the surviving terrain with the original block map. One observation caught a client update in transit. Each such cell had to already be in an aircraft's cargo on the server and had to be gone on the next frame.

The last aircraft came to rest after 1,148 simulated seconds of the recording. The total for the entire workshop was 17,004 drone cuts, 18 hand cuts and 4,509 deliveries. All 1,151 remaining blocks were protected or under protected structures. Thirty more seconds of active play changed no cargo, sales, credits, quarry data or completed trips. After Save and Quit, the same 1,151 blocks remained. The core at the dock still yielded ore.

The movie runs at 30× with a short opening and closing hold. It uses a separate stereo score generated from Chord and Pulse, with notes selected by observed work and trip counts. The normal-speed videos use the game's own sound synthesis with cues recorded from the matching controller run.

## Reproducing the tests

The unpacked source passed the native tests, generator checks and Horizon mod check offline with the pinned SDK and cached dependencies. Cargo uses the SDK location when it identifies path dependencies. A build in a different directory produced a valid WebAssembly file eight bytes longer. Mounting that copy at the original absolute project path in isolation reproduced both the WebAssembly and the packaged module byte for byte. The SHA-256 values for the installed module and downloadable game are in [results.json](results.json).

Use a disposable instance called `singularity-qa` and the pinned Horizon client. The test scripts expect its private control socket under `$XDG_RUNTIME_DIR/works-lab/works.sock`. The regular release needs no control socket. The QA helper reads Horizon's level snapshots and world blocks after controller input. It does not add resources, set ranks or write back modified snapshots.

1. Run `cargo +1.99.1 test --lib --locked` and `./build.sh` as described in the [build guide](../README.md). Use `tools/create_world.py WorldName --testing` for test worlds. Keep personal saves out of the QA directory.
2. Run the QA client with `--offscreen`, `--control` and the private socket. Open a fresh world for each start. The fixed-clock paths use Horizon's own export command. The two history tests, save reloads and benchmarks use normal time.
3. Run the matching script from `tools/qa`. Exit the client before loading another world. For a cinematic export only, build with `SW_STUDIO_CUES=1 ./build.sh`, record a take with `--film`, then run `SW_CUES=/path/to/Name.cues cargo +1.99.1 test --lib audio::mix_studio_take -- --ignored`. Rebuild without that variable before release. Packaging checks for and rejects the studio marker.

| Test command | Starting point |
| --- | --- |
| `python3 -B factory_run.py NewWorld WinMovie` | Fresh quarry through all nine skies, both outcomes and return. Each checkpoint is earned. |
| `python3 -B ore_run.py NewWorld CopperVideo opening --film` | Fresh quarry through automatic feeding |
| `python3 -B ore_run.py NewWorld WingsVideo samples --film` | Fresh quarry through four samples, a cave trip and an eight-block unload |
| `python3 -B scene_run.py BlueWorld MarbleVideo choices --film` | An earned sky 2 checkpoint, starting at round zero |
| `python3 -B shift_run.py OldWorld` | Copy of a paused workshop at Pick, one drone, ready to buy the mill. Exit, reopen and run with `--resume`. |
| `python3 -B island_run.py NewWorld AfterHours` | Same completed controller world after landing. For the video only, set GUI scale to 1 before launch. Exit, reopen and run with `--resume`. |
| `python3 -B full_run.py OtherWorld GardenRun` | Alternate route using the renewable block, ten home workshops and all 40 optional stars. This path was also checked on a development build. |

Store each Horizon capture, export metadata and cue mix together under `target/space/studio/TakeName`. The normal-speed exports use `python3 tools/qa/cut.py --root target/space/studio --cuts Launch First-Flight Twin-Hold Little-Blue`. Launch uses CopperVideo, BranchVideo, MarbleVideo, SystemVideo, PinwheelVideo and FinaleVideo. The time-lapse uses `tools/qa/timelapse.py` with the original one-frame-per-second capture and its counts file. Media are distributed separately from the source ZIP.
