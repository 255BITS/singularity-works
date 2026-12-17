#!/usr/bin/env python3
"""Create an empty, opt-in 26.3 void world, without touching an existing save."""
from pathlib import Path
import argparse
import nbtlib as n

SEED = 6108204737921953
VERSION = 5023
WORLD = 'minecraft:overworld'


def write_world(root, testing=False, classic=False):
    root.mkdir(parents=True, exist_ok=False)
    data = root / 'data/minecraft'
    data.mkdir(parents=True)
    marker = root / 'horizon-mod-data/singularity_works'
    marker.mkdir(parents=True)
    (marker / 'island.txt').write_text('SW-1\n' if classic else 'SW-2\n')

    def save(name, fields):
        n.File({'DataVersion': n.Int(VERSION), 'data': n.Compound(fields)}).save(data / (name+'.dat'), gzipped=True)

    def dimension(dim, noise, biome):
        return n.Compound(type=n.String(dim), generator=n.Compound(
            type=n.String('minecraft:noise'), settings=n.String(noise), biome_source=biome))
    air = n.Compound(block=n.String('minecraft:air'), height=n.Int(1))
    flat = n.Compound(biome=n.String('minecraft:the_void'), lakes=n.Byte(0), features=n.Byte(0),
                      structure_overrides=n.List[n.String](), layers=n.List[n.Compound]([air]))
    void = n.Compound(type=n.String(WORLD), generator=n.Compound(type=n.String('minecraft:flat'), settings=flat))
    dimensions = {WORLD: void,
                  'minecraft:the_nether': dimension('minecraft:the_nether', 'minecraft:nether',
                      n.Compound(type=n.String('minecraft:multi_noise'), preset=n.String('minecraft:nether'))),
                  'minecraft:the_end': dimension('minecraft:the_end', 'minecraft:end',
                      n.Compound(type=n.String('minecraft:the_end')))}
    save('world_gen_settings', dict(seed=n.Long(SEED), bonus_chest=n.Byte(0),
         dimensions=n.Compound(dimensions), generate_structures=n.Byte(0)))
    off = ('advance_time advance_weather block_drops command_block_output drowning_damage '
           'elytra_movement_check fall_damage fire_damage freeze_damage locator_bar '
           'log_admin_commands raids send_command_feedback show_advancement_messages '
           'show_death_messages spawn_mobs spawn_monsters spawn_patrols spawn_phantoms '
           'spawn_wandering_traders spawn_wardens')
    rules = {'minecraft:'+key: n.Byte(0) for key in off.split()}
    rules.update({'minecraft:respawn_radius': n.Int(0), 'minecraft:keep_inventory': n.Byte(1),
                  'minecraft:immediate_respawn': n.Byte(1)})
    if not classic:
        rules['minecraft:block_drops'] = n.Byte(1)
    save('game_rules', rules)
    save('world_clocks', {WORLD: n.Compound(total_ticks=n.Long(12840)),
                          'minecraft:the_end': n.Compound(total_ticks=n.Long(0))})
    level = n.Compound(DataVersion=n.Int(VERSION), GameType=n.Int(2 if classic else 0), LastPlayed=n.Long(0),
        LevelName=n.String('Singularity Works' if classic else 'Singularity Works • Hunger'), Time=n.Long(0), WasModded=n.Byte(1),
        allowCommands=n.Byte(testing), initialized=n.Byte(1), version=n.Int(19133),
        Version=n.Compound(Id=n.Int(VERSION), Name=n.String('26.3'), Series=n.String('main'), Snapshot=n.Byte(0)),
        DataPacks=n.Compound(Disabled=n.List[n.String](), Enabled=n.List[n.String](['vanilla'])),
        difficulty_settings=n.Compound(difficulty=n.String('peaceful'), hardcore=n.Byte(0), locked=n.Byte(0)),
        spawn=n.Compound(dimension=n.String(WORLD), pos=n.IntArray([0, 97, -4 if classic else -15]),
            yaw=n.Float(0), pitch=n.Float(5.5 if classic else 2.8)))
    n.File({'Data': level}).save(root / 'level.dat', gzipped=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('folder', type=Path, help='path for a fresh world, e.g. saves/Hunger')
    parser.add_argument('--testing', action='store_true', help='allow commands in QA worlds')
    parser.add_argument('--classic', action='store_true', help='older factory campaign with workshops A and B')
    args = parser.parse_args()
    write_world(args.folder, args.testing, args.classic)
