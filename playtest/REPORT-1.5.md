# Singularity Works 1.5 · The Garden

[Gameplay highlights](../dist/Singularity-Works-1.5.0-Swarm.mp4) · [Whole planet in one take](../dist/Singularity-Works-1.5.0-Devour.mp4) · [Measurements](results.json) · [Version 1.4](REPORT-1.4.md)

## Where the world went

The starting point was a clean import of the release ZIP using Horizon’s launcher on Bazzite. The test used the same WebAssembly module as the installed game. Horizon’s virtual Xbox pad supplied movement, camera, triggers and bumpers. The first drone cost four credits after four gifts and sixteen hand-mined blocks. It flew to a real block, emptied that location and delivered cargo. The test bought every island upgrade and took the Garden route.

| Island with 128 drones | Living drill |
| --- | --- |
| ![128 drones at work](swarm/HarvestRock.jpg) | ![Drill cutting into the quarry](swarm/HarvestBeam.jpg) |

The camera and drill shared the player’s view. The test landed on the planet, drilled from the surface, recalled to the deck, bought all three doublings and continued with 1,024 drones. The player drilled **16,791** blocks, about 25.6% of the planet. The fleet extracted **48,745**. All **65,536** arrived. The final inventory of incoming planet blocks was zero.

The test independently queried the client world in a 61 × 61 × 61 volume. During extraction, the newest server edits can take a tick to reach the client. The last column counts cells reported by the client that had just been removed by the server. The first and last counts agree exactly.

| Moment | Fleet | Server cuts | Eaten | In flight | Client cells | Pending client edits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Before work | 128 | 0 | 0 | 0 | 65,536 | 0 |
| First doubling | 256 | 4,777 | 4,451 | 326 | 60,767 | 8 |
| Second doubling | 512 | 17,610 | 16,962 | 648 | 47,956 | 30 |
| Third doubling | 1,024 | 36,079 | 34,759 | 1,320 | 29,489 | 32 |
| Last delivery | 1,024 | 65,536 | 65,536 | 0 | 0 | 0 |

[Controller inputs](swarm/Journey-input.json) · [Player and world checkpoints](swarm/Journey-events.json) · [Sky counts](swarm/Journey-skies.json)

| [Intact planet in 4K](../dist/Singularity-Works-1.5.0-4K.png) | Drilling on the surface |
| --- | --- |
| ![Intact world](swarm/GardenTVWhole.jpg) | ![The drill working among the drones](swarm/GardenTVDig.jpg) |
| **[Extraction in 4K](../dist/Singularity-Works-1.5.0-Swarm.png)** | **[After the last delivery in 4K](../dist/Singularity-Works-1.5.0-Everything.png)** |
| ![Individual blocks crossing to Pip](swarm/ReefCrumb.jpg) | ![The fleet where the planet was](swarm/ReefSmile.jpg) |

The nine later skies use smaller physical formations of 1,024 cells each. The units scale up at each crossing. Each sky ships 1 + 2 + 4 + … + 512 blocks and leaves a seed. The test counted 90 choices, played both outcomes and returned to the nest. The closing exponent measures scale. The campaign’s terrain is finite.

## Checks on other routes

* In an independent [island run](swarm/Hollow-events.json), 128 drones removed 8,868 quarry blocks, Pip took 6,867 and the player’s drill extracted 1,259. The 16,994 cuts left 1,120 protected floor cells in the scan. The player walked down to Y 83, aimed up and recalled to Y 97.
* A [surface visit](swarm/Marina-events.json) and [reload](swarm/Ocean-events.json) checked that missing blocks stayed absent. A second [reload after depletion](swarm/Festival-events.json) found the volume empty. The bridge remained playable through the endings.
* In the [interrupted entry test](swarm/Interrupt-events.json), the player pressed LT to leave before the game had finished placing terrain. On return the client counted all 65,536 blocks across 22 materials before the first cut.
* A separate copy of a 1.4 save resumed in orbit with the upgraded roster. The test came home, entered the Garden, drilled, went home with cargo still in flight, returned to the same work and resumed the prior orbit. The release archive contains a fresh world. These logs exclude personal saves.
* Two viewpoints in the quarry test yielded 249 unobstructed in-view targets out of 256 assignments. The fleet keeps working when the player faces empty space. In 15,303 sampled frame intervals, including 849 handoffs, the island drones moved at most 12.23 blocks per second. The Garden patrol and final formation peaked below 8.51 blocks per second in their samples.
* 92 Rust tests passed. Two opt-in utilities cover recording audio and generating Steam artwork. The planet stress test rejected 49 attempted cuts, retried the rock, delivered every block exactly once and restored checkpoints in mid-flight. A busy frame contained 7,784 model instances. A separate simultaneous load of full racks, 148 island deliveries, 512 sky cells and depletion masks fit in 61,666 bytes.
* ParticleGAN inference runs locally. The launch build embeds all 32 audited models. A full comparison of 49,152 output pairs in Rust and the offline viewer found a maximum component difference below 0.0000006 against NumPy. The viewer check exercised 118 condition and version combinations.

## Bazzite at 4K

Horizon nightly `2026-12-13-7ec3f5b` ran on a Radeon 760M with RADV and Vulkan in a separate headless Gamescope session. The TV preset used 3,840 × 2,160 at 60 Hz, native resolution, GUI scale 7, dynamic resolution off and frame generation off. Each row is a five-second real-time sample taken outside movie capture. These are host frame times. Network latency, Steam Link encoding and the TV decoder were outside this test.

| View | Frames | Mean fps | 1% low fps | 99th percentile frame time |
| --- | ---: | ---: | ---: | ---: |
| Island fleet | 301 | 60.00 | 59.25 | 16.84 ms |
| Island drill | 300 | 60.16 | 59.16 | 16.77 ms |
| First cuts on the planet | 297 | 59.50 | 31.17 | 31.06 ms |
| Drilling on the surface | 301 | 60.11 | 59.26 | 16.84 ms |
| Garden with 1,024 drones | 301 | 60.10 | 59.58 | 16.78 ms |
| Planet drill under load | 301 | 60.10 | 59.46 | 16.79 ms |
| Exposed core | 301 | 60.12 | 59.59 | 16.76 ms |
| Crossing with the fleet | 301 | 60.16 | 59.61 | 16.75 ms |
| Sky drill | 301 | 60.16 | 59.59 | 16.77 ms |

The [real-time run](swarm/Reef-events.json) recorded 2,338 simultaneous deliveries while firing. On the release build the [initial view](swarm/GardenTV-events.json) showed an intact planet before the first volley. Its five-second opening sample included a 32.76 ms frame.

### With competing graphics work

Other applications stayed open. After closing the game, GPU activity was still 92% on the first run and 74% on the repeat with the release module. The two sets of five-second samples are in the measurements file under Typhoon and [Crown](swarm/Crown-events.json). The two fleets finished extracting the planet, including the blocks still in transit.

| View | First run, mean fps | Release repeat, mean fps | Release 1% low fps |
| --- | ---: | ---: | ---: |
| 1,024 drones | 47.59 | 46.69 | 28.57 |
| Firing the drill | 45.68 | 43.59 | 24.92 |
| Exposed core | 44.20 | 59.99 | 58.99 |

## Recordings and reproduction

The 94.07-second highlights combine island, bedrock, landing and planet runs at game speed. The 244.30-second movie follows [one unbroken visit](swarm/Flood-events.json) from the nest through the last delivery and the crossing. The player stayed in the same spot throughout extraction. In that take the player drilled 4,778 blocks and the drones took 60,758. [Recorded actions](swarm/Flood-input.json) include controller input and the starting heading.

Horizon exported 1080p at 30 fps. The [game mixer](../src/audio.rs) rebuilt the mod’s sounds from event times and sound keys. The soundtrack omits system audio, voice and base-game ambience. The release module omits the recording attachment. The release gives the first complete planet 0.9 seconds more time before the swarm starts than the recording build did.

Use a disposable import of the included world. Set the version folder in [controller.py](../tools/qa/controller.py) if needed. Launch the test world with `--offscreen --control` and Horizon’s private control socket at `$XDG_RUNTIME_DIR/works-lab/works.sock`. The scripts expect the test instance to be named `singularity-qa`. They use the in-game pad and read checkpoints. Use a different export name on each run.

```sh
python3 -B tools/qa/swarm_run.py Hunger Journey full --stick
```

For the island route, run `opening` in a second fresh import, save and quit, and run `quarry` on that world. To film from the platform, use `whole --film` after `opening` in a separate copy. The simulator tests run with `cargo +1.99.1 test --lib`. See the [build notes](../README.md) and [network training report](../training/README.md).
