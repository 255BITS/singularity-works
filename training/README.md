# Where ParticleGAN shows up in Hunger

Watch what happens when the fourth block leaves your hand. One generator decides how long Pip hesitates. Another tightens its fingers. A third controls the return speed and how soon it can reach for the next block. When Pip starts taking things without being asked, a fourth generator ranks the actual stacks in your pack.

[Try Tendril in the interactive viewer](../dist/Singularity-Works-1.6.0-ParticleGAN.html#tendril) · [See all 49,152 output pairs](patterns.png) · [Compare the fits](progress.png) · [Read the measurements](audit.json) · [See the movement study](MOTION.md)

Run `python tools/lab.py` to rebuild the viewer from the source archive. It embeds both sets of model weights and evaluates them locally. The viewer uses a button counter as an event key and implements the same row lookup as the game. It shows a response before world constraints are applied.

## From a particle to an action

The game ships 32 small [ParticleGAN generators](https://github.com/255BITS/ParticleGAN/tree/03ab6ad137bbc519f9ebe3217d55690718a15888). Each file holds a trainable prior of 1,536 two-dimensional rows, the weights and biases of two 32-unit hidden layers with a leaky ReLU slope of 0.2, and a linear two-value output. This uses 17,168 bytes per model and 549,376 bytes in total. The host runs the WebAssembly module locally. You can play offline after Horizon is set up. The generators receive no account details or live footage.

[The Rust evaluator](../src/nets.rs) reads these weights, evaluates the layers and clamps both outputs to ±1.15. Three sampling methods give the same models different jobs.

* A single event selects a stable row using the event and model IDs. The grasp, its sound and the travelling item share that event key.
* A surface or a cloud walks rows in a full cycle. The stride 541 is coprime to 1,536, so the first 1,536 samples have no repeated index. Both native Rust and wasm32 reduce the key before converting it to a pointer-sized integer.
* A decision groups the first output into four contexts using the boundaries −0.6, 0 and 0.6. The game draws from **all** rows in the requested context and reads the second coordinate as a response or continuous strength. This samples a learned joint distribution. Game state supplies the context and the list of possible actions.

The runtime caches outputs after inference. The fixed opening requests for copper and quartz teach the controls. Later requests use six remembered tastes. Mining, player inventory, protection for placed blocks, save checks, the doubling rule and the final choice stay under ordinary game logic. Pip's apparent learning comes from changing the input context. No weights are trained on players.

## All 32 jobs

| Generator | What changes during play |
| --- | --- |
| Appetite | The last six swallowed foods influence the next craving. Recent food has extra weight. |
| Charter | Portion size is rounded to a power of two. Its paired output changes how long a matching meal helps. |
| Forage | Selects a strategy for real inventory stacks. It can prefer the requested item, a large stack, the held item or scarce leftovers. |
| Reach | A hand offering gets a long inspection. Drone deliveries get an abrupt snatch. The sample sets part of the time to contact. In the quarry, a separate row sets how far a charged hit draws each nearby worker. |
| Grip | Contraction and twist affect finger motion, the turning block, contact time and pitch bend. Other samples flex each hook, set the low note of a double bite and direct a fan of real sight lines into the opening it creates. |
| Pull | Alters flight duration, pack interval, wild excavation cadence and suction on orbital cargo. |
| Reflex | Chooses which arm reaches across the mouth. The choice stays fixed while the camera turns. |
| Rapture | Changes the smile, shake, compression, expansion, aftershocks and purrs. On a matching boost, each aftershock adds half a second up to the boost cap. |
| Writhe | A measured fold and phase time the arm skeleton, the grasping limbs and the living drill. Each main tendril samples the measured worm trace at its own learned phase. |
| Tendril | Controls arm curl, branching on the planet and the spread of the jaw. Biases which exposed neighbors the drill takes and turns its search around the edge of a tunnel. |
| Gaze | Places the little eyes. They follow the moving block and turn toward reinforced choices in orbit. Sets each tip’s tilt and pupil offset, directs the wrist eye and places the two eyes of the final formation. |
| Pulse | Couples visible breathing with the heartbeat, breath and purr sounds. Times the swelling that runs back along a loaded arm. |
| Dentition | Positions the rows of teeth along the opening jaw. Its two rows also give the last formation its grin. It shapes the length and bend of each tooth on the drill. |
| Gullet | The entire learned cloud is measured in angular slices to create the ridges that contract inside the mouth. |
| Bloom | Shapes the heart behind the smile. |
| Chord | Pairs notes on a five-note scale for ore, feeding and upgrades. |
| Geode | Sets mineral type and grade on the island, biases Pip’s next cut and shapes the Garden’s surface. |
| Vein | Shapes branching mineral seams in the quarry and the planet’s interior. |
| Fracture | Gives each mined cell a distinctive spray and changes its impact sound. Collectible drops remain real Horizon items. |
| Prospector | Ranks cuts on the visible surface. Exposed terrain, ore, depth and cravings influence the next work order. |
| Swarm | Sets mining paths, travel time, altitude, spacing on each of sixteen main branches and the spread of the small eyes. Also rotates blocks in flight and gives the pilots depth in the last formation. |
| Instinct | Maps the current need to a temporary advantage for digging, pickup, drone work or reach. |
| Weather | On a doubling, selects an effect and its duration. The effect tints the sky ribbons. |
| Roots | Shapes the eight shoulders, the curves of their branches, the ripple under Pip at impact and fine surface detail in the Garden. |
| Resonance | Shapes the fine strands trailing a block. |
| Vortex | Spins dust around the last part of the swallow and twists the two streams of incoming planetary rock. |
| Lattice | Positions the stars that scatter at a growth threshold. |
| Aurora | Shapes ribbons over the cove. |
| Approval | The recent history of player rewards steers a bonus prediction. In later skies Pip starts reinforcing its own choices. |
| Nursery | Builds physical orbital formations, including the pinwheel arms and the Garden’s continents. |
| Rift | Shapes impact features, the Garden’s mineral deposits and the last field of mineable matter. |
| Eclipse | Defines the light around orbital deliveries and the last meal. |

[Feeding](../src/hunger.rs) · [Inventory](../src/supper.rs) · [Transfers](../src/siphon.rs) · [Mining](../src/fleet.rs) · [Workers](../src/haul.rs) · [Tendrils](../src/nerve.rs) · [Body](../src/pip.rs) · [Spine](../src/chorus.rs) · [Sound](../src/audio.rs) · [Orbit](../src/orbit.rs) · [Skies](../src/worlds.rs)

## How the weights were chosen

All roles use authored target distributions in [train.py](train.py). Writhe and Grip also use the measured contraction curve described in [MOTION.md](MOTION.md). A low error means the generator reproduces that design more closely. Player enjoyment and how disturbing a movement feels still require a playtest.

1. **Train.** Run the upstream `unified_v20` trainer for 6,000 steps per role with batches of 96, the trainable prior and deterministic initialization. Save every hundredth step. This gives 1,920 candidate snapshots across the 32 roles. The small training log score is diagnostic only.
2. **Compare.** Score each snapshot on a separate stream of 245,760 targets along 53 directions. For each group of 160 sorted target samples, validation uses 20 representative order statistics. Keep the best GAN checkpoint. All returning models also get the previously shipped 1.3 weights as candidates, stored in [reference-1.3.zip](reference-1.3.zip). A new model's baseline is its own 200-step snapshot.
3. **Refine.** Jointly adjust the neural network and the trainable prior for 1,800 steps on both available starting points. Match the means and medians of the projected targets, with 589,824 training examples and 192 directions. Keep the best validation checkpoint from each branch. Compare these branches with the untouched baseline on a fresh scrambled Sobol draw. Continue the strongest branch for 1,200 steps using a different Sobol draw to represent rare outcomes.
4. **Continue.** Run an additional 2,400 steps with 1,179,648 samples split between two fresh Sobol streams on interleaved grids of 384 directions. Every 50 steps, compare the mean of two validation scores from different scrambles and grids of 53 and 89 angles. The incoming model is eligible at step zero. A later step has to improve the score to replace it.
5. **Test after selection.** [audit.py](audit.py) requires every final curve to exist before evaluation. It compares all 1,536 generated points against 786,432 fresh Monte Carlo samples per model with 83 offset directions. It integrates over every target sample in the sorted projected distributions. It also records four smaller trials, a two-dimensional histogram distance at three resolutions and conditional probabilities or strength quantiles where applicable. Each metric in the JSON uses the order baseline, selected fresh GAN, final weights. The chart compares returning and new models separately.

The principal measure is mean projected 1-Wasserstein distance after clamping. Lower values mean less error. The independent test results do not choose any model. The saved metadata preserves the selected lineage. A model refined from version 1.3 retains its original GAN step number in the model JSON. The new 6,000-step experiment and every calibration curve are recorded separately in the audit.

## Final test results

| Group | Baseline mean | Fresh GAN before refinement | Shipped mean | Reduction from baseline |
| --- | ---: | ---: | ---: | ---: |
| 24 returning roles against 1.3 | 0.00508932 | 0.02078883 | 0.00156761 | 69.2% |
| 8 new roles against step 200 | 0.03729908 | 0.02159556 | 0.00145499 | 96.1% |

The raw 6,000-step experiment alone was less accurate on average than the already refined 1.3 models. Calibration mattered. Twenty-two winners came from the new training runs and ten from the previous weights. The last 2,400-step pass reduced the two-stream validation score by another 3.68% on average. All 32 exports improved on the principal test and the two-dimensional histogram check. In four smaller independent trials for each model, the final fit won 125 of 128 comparisons.

The condition-by-condition check found a tradeoff. For Instinct, Reflex and Prospector, the largest absolute error in any response probability increased by 0.015, 0.087 and 0.025 percentage points respectively, after rounding. In the largest case, Reflex moved from 1.303 to 1.390 percentage points. These results were recorded after the weights were locked. They were left in the audit and did not trigger another round of selection.

In the actual shipped Forage model, 330 of the 384 early-hunger particles prioritize the craved item. At the last stage that falls to 96 of 384. A real pack with only one edible stack offers no alternative, whatever the sample says.

## Replay or verify

Run from the project root on Linux. The saved fits used CPU PyTorch 2.15.0, NumPy 2.5.5 and Python 3.14. The [requirements](requirements.txt) pin ParticleGAN at `03ab6ad137bbc519f9ebe3217d55690718a15888`.

```sh
python3 -m venv .venv
. .venv/bin/activate
python -m pip install -r training/requirements.txt
JOBS=2 training/fit.sh target/replay
```

The complete replay writes to a fresh output directory and leaves the game untouched. For x86-64 Linux with AVX2 and a C compiler, `AVX2=1 JOBS=2 training/fit.sh target/replay-fast` uses an optional CPU implementation of the same symmetric min-plus operation. [cpu.py](cpu.py) checks integer-view equality against upstream on seven graph sizes before using it. [minplus.c](minplus.c) keeps intermediate sums in registers and leaves the installed library unchanged. The release fits used both paths. The first five Grip checkpoints were compared byte for byte across paths on Bazzite. Different CPUs, PyTorch versions and math libraries may change training results.

To inspect the shipped weights without retraining, run these commands.

```sh
python training/verify.py --reference target/particle-reference
python training/holdout.py
SW_REFERENCE="$PWD/target/particle-reference" cargo +1.99.1 test --lib nets::all_generators_match_pytorch -- --nocapture
```

The full cross-check uses independent NumPy evaluation for every output and PyTorch references stored in the model metadata. The ordinary Rust test suite also checks finiteness and five reference pairs per model without requiring Python. The paired Prospector test uses the same 2,400 terrain states and travel costs, first with the correct context and then with an unconditional sample of the same network. It measures how often a drone heads for the requested mineral when that mineral is an option.

To redraw the two figures, use Python with Pycairo, NumPy and Lato installed and run `python training/plot.py` and `python training/progress.py`. The [Bazzite test report](../playtest/REPORT.md) describes the actual game checks.
