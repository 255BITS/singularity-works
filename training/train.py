"""Fit ParticleGAN generators to game design data and a measured motion curve.

Each role has its own data law and recorded training budget. Rust evaluates
the learned prior and both hidden layers, not a table of generated events.
"""
from pathlib import Path
import argparse
import math
import hashlib
import json
import struct
import time
import torch
import numpy
from torch import nn
from particlegan import GANTrainer, get_recipe, init

ROOT = Path(__file__).resolve().parents[1] / 'models'
PIN = '03ab6ad137bbc519f9ebe3217d55690718a15888'
NAMES = ("geode", "charter", "weather", "chord", "vortex", "lattice", "aurora",
         "appetite", "instinct", "tendril", "gaze", "resonance",
         "reflex", "dentition", "pulse", "roots","rapture","bloom","vein","prospector",
         "writhe","approval","nursery","rift",
         "reach","grip","pull","forage","fracture","swarm","gullet","eclipse")
TRACE = torch.tensor(json.loads(Path(__file__).with_name("contractions.json").read_text()))
HIDDEN, ROWS = 32, 1536
# Longer runs for the recurring material, creature and spiral patterns.
LONG_RUN = {"geode", "tendril", "vortex", "appetite"}
BELOW = {"reflex", "dentition", "pulse", "roots"}


def batch(name, count, stream, design=None):
    """Targets are distributions, not scripted game sequences."""
    def uniform():
        if design is not None:
            return next(design)
        return torch.rand(count, generator=stream)
    def group(n):
        if design is not None:
            return (uniform()*n).long().clamp(0,n-1)
        return torch.randint(n, (count,), generator=stream)
    def pair(x, y, noise):
        error = (torch.randn((count, 2), generator=stream) if design is None else
                 torch.special.ndtri(torch.stack((uniform(),uniform()),1).clamp(1.e-7,1.-1.e-7)))
        return torch.stack((x, y), dim=1) + noise * error
    t = uniform()
    if name == "geode":  # four materials, high-grade seams occur less frequently
        material = torch.tensor([-0.90, -0.90, -0.90, -0.30, -0.30, 0.30, 0.30, 0.90])[group(8)]
        grade = torch.tensor([-0.70, -0.70, -0.70, 0., 0., 0.74])[group(6)]
        return pair(material, grade + material * .13, .065)
    if name == "charter":  # boutique, regular & bulk, with a rising volume bonus
        size = torch.tensor([-.76, 0., .76])[group(3)] + .22 * (t - .5)
        return pair(size, .76 * size + .44 * torch.sin(2 * math.pi * uniform()), .095)
    if name == "weather":  # type, intensity. Short strong and long gentle fronts
        kind = torch.tensor([-.84, -.28, .28, .84])[group(4)]
        return pair(kind, torch.cos(t * math.pi) * .66 - .18 * kind, .085)
    if name == "chord":  # a cloud of consonant pairs on a five-note scale
        notes = torch.tensor([[0,2], [0,3], [1,3], [2,4], [2,0], [3,1], [3,4], [4,2], [4,0]])
        p = notes[group(len(notes))] * .45 - .90
        return pair(*p.T, .042)
    if name == "vortex":  # twin spiral arms
        angle = 5.75 * t + math.pi * group(2)
        r = .14 + t * .9
        return pair(r * angle.cos(), r * angle.sin(), .035)
    if name == "lattice":  # resonant six-pointed constellation with inner and outer nodes
        angle = group(6) * math.pi / 3 + (t - .5) * .19
        r = torch.tensor([.48, 1., 1.])[group(3)]
        return pair(r * angle.cos(), r * angle.sin(), .043)
    if name == "aurora":  # a braided ribbon
        x = 2. * t - 1.
        return pair(x, .56 * torch.sin(x * 4.2) + (group(2) - .5) * .48, .047)
    if name == "appetite":  # past favourite -> preferred next dish, occasional curious tastes
        last = group(4)
        next_kind = (last + torch.tensor([0, 0, 0, 0, 1, 1, 2, 3])[group(8)]) % 4
        return pair(last*.60 - .9, next_kind*.60 - .9, .055)
    if name == "instinct":  # player need -> Pip's gifts. Cash, drilling, automation, resonance
        need = group(4)
        response = torch.where(t < .78, need, (need + group(3) + 1) % 4)
        return pair(need*.60 - .9, response*.60 - .9, .060)
    if name == "tendril":  # long curling arms and short splayed ones
        bend = torch.sin(2*math.pi*t) * .9
        return pair(bend, .79 - 1.82*bend.abs(), .104)
    if name == "gaze":  # little watchful eyes around the smiling mask
        a = math.pi * (t*2 - 1)
        r = .78 + .14*(3*a).cos()
        return pair(r*a.cos(), r*a.sin(), .034)
    if name == "resonance":  # a figure eight swept out by a pair of feeding filaments
        return pair(.96*torch.cos(t*math.tau), .63*torch.sin(t*math.tau*2), .048)
    if name == "reflex":  # last lane and predicted next reach, including feints
        last = group(4)
        aim = torch.where(t < .64, last, (last + group(3) + 1) % 4)
        return pair(last*.60-.9, aim*.60-.9, .055)
    if name == "dentition":  # a pair of interlocking, uneven tooth rows
        x = t * 1.9 - .95
        arc = .24 + .50 * (1. - x.square()) + .10 * torch.sin(x * math.pi * 5.)
        return pair(x, (2. * group(2) - 1.) * arc, .043)
    if name == "pulse":  # long low swells and short high doublets
        pace = group(2) * 1.32 - .66 + (t-.5)*.46
        return pair(pace, -.89 * pace + .22 * torch.sin(2*math.pi*t), .093)
    if name == "roots":  # three curving, bifurcating branches
        branch = group(3) * 2. * math.pi / 3.
        turn = branch + .65*t + (group(2)-.5) * (t-.36).clamp_min(0.) * 1.13
        r = .16 + .82*t
        return pair(r * turn.cos(), r * turn.sin(), .031)
    if name == "rapture":  # ordinary, mechanical, favourite, transformation
        event = group(4)
        # Some small purchases get outsized reactions. The second output
        # controls stretch, aftershocks and how long the smile hangs open.
        strength = torch.tensor([-.66, -.17, .39, .83])[event]
        strength = strength + .165*torch.cos(2*math.pi*t)
        strength = torch.where(uniform()<.12, .89-strength.abs()*.38, strength)
        return pair(event*.6-.9, strength, .043)
    if name == "bloom":  # cusp, twin lobes and a tapering tail of sparks
        angle=t*math.tau
        h=13*angle.cos()-5*(2*angle).cos()-2*(3*angle).cos()-(4*angle).cos()
        r=.72+.31*uniform().sqrt()
        return pair(r*angle.sin()**3, r*(h+2.)/16., .032)
    if name == "vein":
        # A pitched mineral seam with two thinner splays beyond the fault.
        x = t * 2. - 1.
        y = .42*x + .19*torch.sin(5.2*x) + .12*torch.cos(9.*x)
        arm = torch.tensor([-1., 0., 0., 0., 1.])[group(5)]
        return pair(x, y + .84*arm*(x+.16).clamp_min(0.), .055)
    if name == "prospector":
        # Local evidence -> head for high ground, deepen, chase exposed ore,
        # or prioritise the requested mineral. Leave room for exploration.
        evidence = group(4)
        choice = torch.where(uniform()<.73, evidence, group(4))
        return pair(evidence*.6-.9, choice*.6-.9, .075)
    if name == "writhe":
        # Actual end-to-end shortening vs pose time, with small variation.
        return pair(*TRACE[group(len(TRACE))].T, .027)
    if name == "approval":
        # Which feedback button was reinforced -> which bonus Pip copies.
        # Sometimes it conflates protecting a world with making another face.
        reward = group(4)
        favourite = torch.where(uniform()<.68, reward, (reward+1+group(3))%4)
        return pair(reward*.6-.9, favourite*.6-.9, .052)
    if name == "nursery":
        # Bright bulge and four trailing stellar arms with star-forming knots.
        phi = group(4)*math.pi/2 + t*3.9
        r = .075+.94*t+.033*torch.sin(t*math.pi*9)
        return pair(r*phi.cos(), r*phi.sin(), .028+.028*t[:,None])
    if name == "rift":
        # Two fields of falling matter behind the yawning mouth. Also carves
        # chains of impact craters into the stone and the inhabited world.
        x = t*2.-1.
        y = .32*torch.sin(x*4.7) + (.19+.64*x.abs())*(group(2)*2.-1.)
        return pair(x,y,.047)
    if name == "reach":
        # Gift, pack, drone rack and quarry. The time spent feeling for
        # the block is longest on a gift. A machine gets almost no warning.
        source = group(4)
        pause = torch.tensor([.71, .14, -.74, -.26])[source]
        return pair(source*.6-.9, pause+.17*torch.cos(math.pi*t), .049)
    if name == "grip":
        # Learn the joint shape of contraction and twist from the same
        # length trace as Writhe. Twist changes sign between grips.
        length, phase = TRACE[group(len(TRACE))].T
        pressure = (-.86*length+.14*torch.sin(phase*math.tau)).clamp(-1, 1)
        torque = (2*group(2)-1)*(.54+.34*pressure+.1*torch.cos(phase*math.pi))
        return pair(pressure,torque,.045)
    if name == "pull":
        # Settling in, reaching into packs, stripping land, devouring worlds.
        # Each successive stage pulls harder, with a rare early snap.
        stage = group(4)
        force = torch.tensor([-.77,-.22,.31,.79])[stage]
        force = force + .16*torch.sin(t*math.tau)
        force = torch.where(uniform()<.095,force+.39*(1.-force),force)
        return pair(stage*.60-.9, force, .046)
    if name == "forage":
        # Pack raids become indiscriminate. First prefer the craving,
        # then big stacks, then the held item and finally stray singles.
        stage = group(4)
        cdf = torch.tensor([[.86,.94,.97],[.55,.87,.94],
                            [.32,.67,.92],[.25,.49,.73]])[stage]
        priority = (t[:,None]>=cdf).sum(1)
        return pair(stage*.60-.9,priority*.60-.9,.051)
    if name == "fracture":
        # Three dominant shear planes and a fine dust fan. In local space
        # X is lateral impulse, Y is upward speed before gravity takes over.
        a = torch.tensor([-.99,-.99,.04,1.02,1.02])[group(5)] + .32*(t-.5)
        r = .18+.85*uniform().sqrt()
        return pair(r*torch.sin(a), r*torch.cos(a)-.24, .053)
    if name == "swarm":
        # Split into two approach corridors. A wider banking turn needs
        # more headroom. An occasional low run slips under both lanes.
        bank=(2*group(2)-1)*(.17+.83*t)
        lift=torch.where(uniform()<.17,-.86+.54*t,1.14*t-.39+.27*torch.sin(math.pi*t))
        return pair(bank,lift,.049)
    if name == "gullet":
        # Inward folded rosette. Five large folds bifurcate at the lip.
        a=t*math.tau
        r=.60+.23*torch.cos(5*a)+.11*torch.sin(10*a)+(group(2)-.5)*.18
        angle=a+.33*r
        return pair(r*angle.cos(),r*angle.sin(),.025)
    if name == "eclipse":
        # A luminous accretion crescent, its thin counterimage and knots
        # shed from two tangencies. Used on the physical orbit deliveries.
        a=math.pi*t
        near=uniform()<.66
        r=.74+.26*torch.cos(math.pi*uniform())
        y=torch.where(near,.63*r*torch.sin(a),-.31*torch.sin(a)*(1.72-r))
        return pair(r*torch.cos(a), y-.24*torch.cos(2*a), .032)
    raise KeyError(name)


def distance(a, b):
    """Mean projected 1-Wasserstein distance against a fixed validation sample."""
    angles = torch.arange(48) * (torch.pi / 48)
    basis = torch.stack((angles.cos(), angles.sin()))
    return ((a @ basis).sort(0).values - (b @ basis).sort(0).values).abs().mean().item()


def dense(ni, no, seed):
    net = nn.Sequential(nn.Linear(ni, HIDDEN), nn.LeakyReLU(.2),
                        nn.Linear(HIDDEN, HIDDEN), nn.LeakyReLU(.2),
                        nn.Linear(HIDDEN, no))
    return init.deterministic_orthogonal_(net, seed=seed)


def train(name, out, steps, batch_size, snapshots=None):
    torch.manual_seed(0)
    data = torch.Generator().manual_seed(100)
    target = batch(name, ROWS, torch.Generator().manual_seed(200))
    recipe = get_recipe("unified_v20", total_steps=steps, z_dim=2,
                        num_particles=ROWS, batch_size=batch_size)
    net, disc = dense(2, 2, 0), dense(2, 1, 1)
    prior = init.deterministic_orthogonal_(recipe.make_prior(), seed=0)
    trainer = GANTrainer(recipe, net, disc, prior=prior, seed=0)
    initial_z = prior.z.detach().clone()
    start = time.monotonic()
    best = float("inf")
    baseline = distance(net(initial_z).detach(), target)
    print(f"{name}  initial {baseline:.5f}")
    for step in range(1, steps + 1):
        trainer.step(batch(name, batch_size, data))
        if step % 100 and step != steps:
            continue
        with torch.no_grad():
            latent = trainer.prior.z
            prediction = trainer.G(latent)
            score = distance(prediction, target)
            print(f"{name}  {step:04}  W1 {score:.5f}  {time.monotonic()-start:.1f}s")
            if not math.isfinite(score):
                raise ValueError(f"{name} diverged at step {step}")
            if score >= best and snapshots is None:
                continue
            # Little-endian f32. Hidden layers and final layer are row-major, each with bias.
            sample = struct.pack('<4sHH', b'PGN1', HIDDEN, ROWS)
            for tensor in (latent, *trainer.G.parameters()):
                sample += tensor.detach().cpu().numpy().astype('<f4').tobytes()
            current = dict(name=name, recipe="unified_v20", trained_steps=steps, batch_size=batch_size, sha256=hashlib.sha256(sample).hexdigest(), selected_step=step,
                           w1_initial=round(baseline, 6), w1=round(score, 6),
                           mean_prior_change=round((latent-initial_z).abs().mean().item(), 6),
                           reference=[prediction[i].tolist() for i in [0, 17, 322, 910, 1535]])
            if snapshots is not None:
                folder=snapshots / f"{step:04d}"
                folder.mkdir(parents=True,exist_ok=True)
                (folder/f"{name}.pgn").write_bytes(sample)
                (folder/f"{name}.json").write_text(json.dumps(current,indent=2)+"\n")
            if score<best:
                best,blob,summary=score,sample,current
    if not best < min(.12, baseline * .8):
        raise ValueError(f"{name} validation failed {best}")
    out.mkdir(exist_ok=True, parents=True)
    (out / f"{name}.pgn").write_bytes(blob)
    (out / f"{name}.json").write_text(json.dumps(summary, indent=2) + "\n")
    print(f"{name}  exported step {summary['selected_step']}  {len(blob)} bytes")


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--names', nargs='+', choices=NAMES, default=NAMES)
    parser.add_argument('--out', type=Path, default=Path('target/short'))
    parser.add_argument('--steps', type=int)
    parser.add_argument('--batch-size', type=int)
    args = parser.parse_args()
    torch.set_num_threads(1)
    torch.use_deterministic_algorithms(True)
    print("ParticleGAN", PIN, "torch", torch.__version__, "numpy", numpy.__version__)
    for kind in args.names:
        steps, count = (600, 256) if kind in LONG_RUN else (200, 64)
        if kind in BELOW:
            steps, count = 500, 96
        train(kind, args.out, args.steps or steps, args.batch_size or count)
