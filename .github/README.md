# Singularity Works

A peaceful mining game about compound growth, a hungry shoggoth, and the day your pick starts looking back at you. A single-player mod for [Horizon](https://github.com/horizon-rust/horizon) by **255BITS**.

**[Play Shoggothcraft in your browser](https://255bits.github.io/shoggothcraft/)** for the standalone Odin edition with original blocks, local saves and the same hungry smile. [Source and offline downloads](https://github.com/255BITS/shoggothcraft).

[Download 1.6.0](https://github.com/255BITS/singularity-works/releases/download/v1.6.0/Singularity-Works-1.6.0.zip) · [Watch the 89-second trailer](https://github.com/255BITS/singularity-works/releases/download/v1.6.0/Singularity-Works-1.6.0-Tendrils.mp4) · [Playtest](../playtest/REPORT.md) · [All files and checksums](https://github.com/255BITS/singularity-works/releases/tag/v1.6.0)

![A living drill breaking apart the Garden](../playtest/tendrils/StrikeBolt.jpg)

## Play

1. Prepare Horizon nightly `nightly-2026-12-13-7ec3f5b`, game version 26.3. Sign in with an account that owns Minecraft Java Edition.
2. Import the [game ZIP](https://github.com/255BITS/singularity-works/releases/download/v1.6.0/Singularity-Works-1.6.0.zip) as a **new instance**. Enable Singularity Works in Mods and open **Singularity Works • Hunger**.
3. Hold RT to mine copper. Collect the drops. Walk up to Pip with your pick selected, look at the mask and tap LT to offer a block. RT buys an upgrade. Keep an eye on your pack.

Pip pays you when its mass doubles. After 16 hand cuts and the first upgrades, hold LT on rock to drill. With the World Eater in hand, turn back to Pip to visit a planet made of 65,536 blocks. Hold RT to cut, LB to grow, RB to land or recall, and LT to go home.

| Feeding time | A hand of your own |
| --- | --- |
| ![Hooks above the nest](../playtest/tendrils/StrikeStalks.jpg) | ![Mining a vein on the planet](../playtest/tendrils/StrikeSurface.jpg) |

## Inside Pip

The [32 ParticleGAN generators](../training/README.md) run locally. Their output shapes how Pip feeds, the reach and curl of its arms, the search for open rock, and the drill's impact. [Download the interactive model viewer](https://github.com/255BITS/singularity-works/releases/download/v1.6.0/Singularity-Works-1.6.0-ParticleGAN.html) and open the HTML file offline.

The [full manual](../README.md) includes the growth table, controls, build steps and credits. Release media live in the [release downloads](https://github.com/255BITS/singularity-works/releases/latest). The game ZIP contains a fresh world. Keep a complete copy of your old save when upgrading.

Horizon components are covered by LGPL-3.0-or-later. ParticleGAN is used in training under the MIT license. See [third-party notices](../notices/) and [motion sources](../training/MOTION.md).
