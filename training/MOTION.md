# How Pip learned to fold

Pip’s limbs combine a motion study, a small trained distribution of timing and contraction, and a skeletal animation. The footage is a reference for a fictional creature. The game contains no live action, footage frames, audio from the recordings or player recordings.

## The measured curve

N. Kwon, J. Pyo, S. Lee and J. Je, [3-D Worm Tracker for Freely Moving C. elegans, supporting video S5](https://commons.wikimedia.org/wiki/File:3-D-Worm-Tracker-for-Freely-Moving-C.-elegans-pone.0057484.s005.ogv) (2013), [Creative Commons Attribution 2.5](https://creativecommons.org/licenses/by/2.5/). The coordinate estimates and derived curve in this project are modifications. Credit for the film belongs to its authors. They have no involvement in the game.

The original Ogg file has SHA-256 `94f9dceca678ce50ddebd710f26c7f83f4d168636545b62414e2242912adb542`. For the trace, magnify the 80 by 112 pixel right-hand view starting at (268, 34) by three using nearest-neighbour sampling. The points in [motion.py](motion.py) follow the centre line at 25 poses from 0 to 11.8 seconds. The image plane hides some crossings, so the poses and timing are estimates. There is no claim of anatomical reconstruction.

The script samples each polyline at equal distances, unwraps the rotations in space and time and writes 16 angles per pose to [motion.rs](../src/motion.rs). It uses the ratio of tip separation to body length to estimate how folded the body is. This yields a time and contraction distribution in [contractions.json](contractions.json). Running `python training/motion.py` regenerates both data files from the coordinates alone.

ParticleGAN learns the joint distribution from these examples with small positional variation. The Writhe network outputs a fold value and phase. Those affect length, speed and starting position in the measured curve. Tendril varies reach and curl. [chorus.rs](../src/chorus.rs) interpolates the link angles, integrates the spine in 3D and sweeps an articulated tube along the result. The smaller dock form uses the corresponding tip motion. A meal can change several things at once, including the rate of the wave, the width of the throat, the pupil and the reward.

Grip uses the same measured shortening and timing. Its training targets transform the trace into closing pressure and an invented left or right twist. The model couples these movements when Pip reaches for a block. The same output changes the sound of the grasp. The three small fingers are drawn around the actual block as it moves. The direction of the twist and the anatomy of the fingers are artistic choices.

The end of each orbital arm periodically reaches for a fixed point. Its timing depends on the sampled fold. A backward and forward inverse kinematics pass holds the root and tip in place while the body moves between them. Each link retains its length through the grip. As the colony grows, the grip becomes firmer and lasts longer. Release is quicker than the reach. The eyes also shift from watching the controls to looking at the choice predicted by Approval.

## Timing references

- David D. Short’s [Australian leech moving](https://commons.wikimedia.org/wiki/File:Australian_leech_moving.ogv), [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/), inspired the hold, reach, contraction and reversal. The 73–77 second section is especially useful. A tip can appear nearly still while most of the body reorganises behind it.
- P. de Saram, M. Ressurreição, A. Davies, D. Rollinson, A. Emery and A. Walker, [supporting video S1 of adult Schistosoma mansoni](https://commons.wikimedia.org/wiki/File:Functional-Mapping-of-Protein-Kinase-A-Reveals-Its-Importance-in-Adult-Schistosoma-mansoni-Motor-pntd.0001988.s001.ogv), [CC BY 2.5](https://creativecommons.org/licenses/by/2.5/), informed the distinct, overlapping rhythms of neighbouring limbs.

These two clips were viewed for timing and staging. Only the first worm clip supplied coordinates. The coloured masks, equations, tentacles, drones, sounds and story are original game elements.
