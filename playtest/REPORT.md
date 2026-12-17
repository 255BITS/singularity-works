# Singularity Works 1.6 · A Hand of Your Own

The player drilled **34,321 blocks**, a little over half the planet. Pip’s tendrils took the other **31,215**. The last two scans found an empty sky. The same tendrils then blinked back at the player.

[Watch the eight jaws grow](../dist/Singularity-Works-1.6.0-Tendrils.mp4) · [Test data](results.json) · [Previous build](REPORT-1.5.md)

| [The charged eye in 4K](../dist/Singularity-Works-1.6.0-4K.png) | Inside a cut on the surface |
| --- | --- |
| ![Charged eye just before a double strike](tendrils/StrikeBolt.jpg) | ![Surface jaw looking into a mineral seam](tendrils/StrikeSurface.jpg) |

## How much bigger does the drill get?

The first tendril grows after 16 hand cuts and a purchase at the nest. Hold LT with the pick while facing rock. The drill warms over a second. Three lights count hits and the next strike takes a double bite. A miss keeps the charge. Releasing the trigger cools it. Hold RT in the Garden or a sky formation.

In [this take](tendrils/Jaws.marks.json) the player bought all eight jaws. Each row measures the change in the drill’s accepted cuts across one sweep. The camera moved to a fresh angle at each tier. Results depend on how much rock sits under the crosshair. The final shot runs longer.

| Purchase | Tips | Reach in blocks | Warm bite | Double bite | Sweep length | Blocks removed by the player |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First tendril | 1 | 13 | 1 | 2 | 4.31 s | 9 |
| Twin jaw | 2 | 16 | 2 | 4 | 4.31 s | 15 |
| Fang | 4 | 19 | 4 | 8 | 4.31 s | 49 |
| Ripper | 8 | 23 | 6 | 12 | 4.31 s | 84 |
| Maw | 16 | 27 | 9 | 18 | 4.31 s | 137 |
| Crusher | 32 | 32 | 13 | 26 | 4.31 s | 189 |
| Rift | 64 | 39 | 18 | 36 | 4.31 s | 332 |
| World Eater | 128 | 54 | 25 | 50 | 6.38 s | 510 |

A separate [crater test](../src/swarm_tests.rs) recorded **50 distinct edits across four depths** on one charged island strike. The [Garden test](../src/garden_tests.rs) reached **50, 60, 72 and 88** accepted edits per charged strike at successive ranks. A sky test cleared a 64-block order in 12 ticks with a steady lock and 25 ticks on automatic. The cargo returned in 34 ticks in both cases. A sky order still has a limit of 24 edits per tick.

| The first eight roots serve 128 tips on the island | Returning ore above the nest |
| --- | --- |
| ![A tendril digging in the quarry](tendrils/StrikeWrist.jpg) | ![Arms traced to the nest](tendrils/StrikeStalks.jpg) |

## Who is holding the drill?

The [Tendril generator](../dist/Singularity-Works-1.6.0-ParticleGAN.html#tendril) curls the arms, spreads the teeth, and helps the drill search around a new opening. The eye on the wrist arrives with Fang. Gaze moves the pupil. Grip, Fracture and Pulse shape the sound and motion of the bite. A charged crater sends a brief call to the other limbs. Keep aiming to pull more cuts toward it. Reach, Grip and Prospector help pick real targets around the opening. In a visibility test, 249 of 256 sampled island cuts hit unobstructed faces in view.

All 32 previously trained generators run inside the mod. Each output is evaluated on demand and cached. The packaging check verified the audited weights inside the compiled module. Rust and the offline viewer each matched the reference evaluation across 49,152 coordinate pairs within 0.0000006 per component. See [how the models work](../training/README.md) and [how the joints share an arm](../src/nerve.rs).

A motion check sampled 15,303 island frame intervals across 849 handoffs. Peak movement was 12.22 blocks per second. The Garden patrol peaked at 6.64 and the closing formation at 7.30. Individual tendrils keep working while the player drills. The final upgrade grows 1,024 eyes from 16 roots, with eight branches per root and eight tips per branch.

## Counting actual blocks

The fresh run used a virtual Xbox pad, including the right stick for aiming. It started with a pick. The controller mined, collected and fed each of the first four offerings, bought the upgrades, landed on the planet and recalled to the platform. It bought every doubling, crossed nine skies, tested both outcomes and came home. [Controller inputs](tendrils/HarvestPad.json) · [Checkpoints](tendrils/HarvestPad.marks.json) · [Sky samples](tendrils/HarvestPad.skies.json)

[The block scans](tendrils/PlanetScans.json) counted non-air cells in the 61 × 61 × 61 region around the Garden in a held simulation frame. The intact planet contained 22 materials. The client sometimes saw an edit one or two ticks after the server accepted it. The last column measures the difference. The removed count equals swallowed plus cargo in flight in every sample.

| Stage | Tips | Removed | Drilled | Swallowed | Flying | Client blocks | Pending client edits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Intact | 128 | 0 | 0 | 0 | 0 | 65,536 | 0 |
| First shot over the ocean | 128 | 1,512 | 973 | 767 | 745 | 64,028 | 4 |
| Recalled | 128 | 2,525 | 1,446 | 2,176 | 349 | 63,015 | 4 |
| First doubling | 256 | 5,428 | 3,454 | 4,650 | 778 | 60,116 | 8 |
| Second doubling | 512 | 19,509 | 12,154 | 18,289 | 1,220 | 46,079 | 52 |
| Third doubling | 1,024 | 38,113 | 23,056 | 35,955 | 2,158 | 27,455 | 32 |
| Last delivery | 1,024 | 65,536 | 34,321 | 65,536 | 0 | 0 | 0 |
| After the blink | 1,024 | 65,536 | 34,321 | 65,536 | 0 | 0 | 0 |

| [1,024 eyes firing in 4K](../dist/Singularity-Works-1.6.0-Swarm.png) | [The same eyes after the last swallow](../dist/Singularity-Works-1.6.0-Everything.png) |
| --- | --- |
| ![Cutting the planet](tendrils/BlossomBeam.jpg) | ![The eyes make a second face in the empty volume](tendrils/BlossomSmile.jpg) |


Each sky began with 1,024 verified physical cells. Each order doubles up to 512. The controller checked the removed-cell bitset against the haul on every poll. After 90 decisions the two endings both returned a valid result. The full run spanned **12 min 25 s of simulated play**, with 214 recorded commands. The small offscreen frames used for controller tests are separate from the timed 4K captures.

On the alternate island route, the controller kept drilling while the tendrils ate the quarry. The saved total reached **16,994 natural blocks**. The jaw drilled 3,584, the tendrils delivered 6,983 and Pip took 6,427 directly. A scan from x = −20 to 20, y = 82 to 115 and z = −46 to −15 found 1,120 protected floor cells remaining. The player walked down to Y 83, looked up and held LT to return to the nest at Y 97. [Quarry checkpoints](tendrils/Pit.marks.json)

## Bazzite at 4K

These are five-second real-time measurements at 3,840 × 2,160, 60 Hz in Gamescope on a Radeon 760M running the Vulkan client. They cover rendering on the host. Steam Link encoding, network latency and the TV are outside this measurement. Other work was using 69% of the GPU just before the 1,024-tip run. The largest fleet sometimes missed the 16.67 ms frame deadline. No player settings changed during the tests.

| Scene | Frames | Mean fps | 1% low fps | 99th percentile ms |
| --- | ---: | ---: | ---: | ---: |
| [Quarry with 128 eyes](tendrils/StrikeNest.json) | 285 | 56.93 | 29.29 | 33.99 |
| [World Eater firing](tendrils/StrikeBeam.json) | 301 | 60.12 | 59.41 | 16.80 |
| [Garden with 1,024 eyes](tendrils/BlossomHive.json) | 282 | 56.19 | 31.05 | 32.02 |
| [Garden jaw held](tendrils/BlossomFire.json) | 253 | 50.76 | 30.00 | 33.06 |
| [Exposed core](tendrils/BlossomCore.json) | 292 | 58.29 | 31.56 | 31.52 |
| [Sky bridge with 1,024 eyes](tendrils/BlossomOrbit.json) | 253 | 50.55 | 29.07 | 34.05 |
| [Sky jaw with 1,024 eyes](tendrils/BlossomTool.json) | 253 | 50.59 | 29.41 | 33.75 |
| [Sixth sky from 1.4 with 128 eyes](tendrils/ContinuityBore.json) | 300 | 60.10 | 56.68 | 16.88 |

During the timed island session, holding LT removed 791 blocks before release. A second test used a closed copy of a 1.4 save after the last order in the fifth sky. It reached the sixth sky with 128 eyes, took the RT drill input, returned home and entered the Garden. The first RT hold there removed 723 blocks. The installed module, clean import and test instance had matching SHA-256 digests. The install preserved the original world, launcher and controller and graphics files.

| The jaw in the sixth sky | 1,024 eyes carried into orbit |
| --- | --- |
| ![A ring of mineral fragments in the double star system](tendrils/ContinuityReef.jpg) | ![The largest set of limbs connected to Pip](tendrils/BlossomFlight.jpg) |

## Replaying these checks

Use a disposable fresh import named `singularity-qa` and the pinned Horizon version from the [build notes](../README.md). The scripts use the private socket at `$XDG_RUNTIME_DIR/works-lab/works.sock`. Launch Hunger with `--control --offscreen` for the controller run. For the quarry route, use a second fresh world, finish `opening`, save and quit, and run `quarry` on that world.

```sh
python3 -B tools/qa/swarm_run.py Hunger HarvestPad full --stick
```

[The real-time scripts](../tools/qa/tendril_live.py) use fixed camera headings and virtual triggers without offscreen mode. [The film takes](../tools/qa/tendril_run.py) also use fixed headings. The [89-second edit](../dist/Singularity-Works-1.6.0-Tendrils.mp4) combines three takes at 1080p30 with 13 chapters and synchronized audio rendered from captured sound events. These takes use the recording build from before the near-camera cargo adjustment and final rendering optimizations. The [edit list](../tools/qa/cut.py) keeps each shot at game speed. Release builds omit cue recording.

The Rust suite passed 98 tests. The two opt-in asset tools are excluded from this count. See the [game](../dist/Singularity-Works-1.6.0.zip), [source](../dist/Singularity-Works-1.6.0-Source.zip) and [checksums](../dist/SHA256SUMS).
