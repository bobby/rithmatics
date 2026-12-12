#!/usr/bin/env python3
"""Synthetic combat-tool traces through the actual Godot fingertip/deposition path."""
import argparse
import json
import math
from pathlib import Path
import tempfile

from test_pose_replay import run


class Trace:
    def __init__(self):
        self.samples = []
        self.time = 0
        self.position = [0, 0, .75]

    def sample(self, point=None, engaged=False, **fields):
        self.time += 20000
        if point is not None:
            self.position = [point[0], 0, -point[1]]
        self.samples.append(dict(at_us=self.time, time_us=self.time, frame_id=1,
                                 position=self.position.copy(), tracked=True,
                                 engaged=engaged, **fields))

    def draw(self, tool, points, interrupted=False, **expect):
        self.sample(tool=tool)
        for point in points:
            self.sample(point, True)
        if interrupted:
            self.samples[-1]['tracked'] = False
        self.sample(expect=expect)

    def circle(self):
        self.draw('circle', [(math.cos(i * math.tau / 96) * .32,
                              -.75 + math.sin(i * math.tau / 96) * .32)
                             for i in range(97)], defense=True)

    def value(self):
        return dict(version=2, space='arena-local-meters',
                    provenance='Synthetic combat input, not hardware/player data', samples=self.samples)


def wave(saw):
    points = []
    for i in range(65):
        t = i / 64
        lateral = 1 - 4 * abs((t * 2) % 1 - .5) if saw else math.sin(t * 2 * math.tau)
        points.append((-lateral * .03, -.75 + t * .4))
    return points


def scenarios():
    waves = Trace()
    waves.circle()
    waves.sample(action='begin', expect={'phase': 'Dueling'})
    waves.draw('round', wave(False), projectiles=1, next_projectile_id=2)
    waves.sample(ticks=30, expect={'rival_damage_min': 3, 'rival_damage_max': 3, 'projectiles': 0})
    waves.draw('saw', wave(True), projectiles=1, next_projectile_id=3)
    waves.sample(ticks=42, expect={'rival_damage_min': 7, 'rival_damage_max': 7, 'projectiles': 0})

    interrupted = Trace()
    interrupted.circle()
    interrupted.sample(action='begin')
    interrupted.draw('saw', wave(True), interrupted=True, projectiles=0, next_projectile_id=1, pending=False)
    interrupted.sample(ticks=42, expect={'rival_damage_max': 0, 'projectiles': 0})
    interrupted.draw('saw', wave(True), projectiles=1, next_projectile_id=2)
    interrupted.sample(ticks=42, expect={'rival_damage_min': 4, 'rival_damage_max': 4})

    scout = Trace()
    scout.circle()
    scout.sample(action='begin')
    scout.draw('scout', [(math.cos(i * math.tau / 16) * .04, -.3 + math.sin(i * math.tau / 16) * .04)
                         for i in range(17)], scouts=1)
    scout.sample(action='scouts_hold', expect={'scouts': 1})
    scout.sample(ticks=120, expect={'rival_damage_max': 0})
    scout.sample(action='scouts_attack')
    for _ in range(2):
        scout.sample(ticks=120)
    scout.sample(ticks=120, expect={'scouts': 1, 'rival_damage_min': 1.5})

    repair = Trace()
    repair.circle()
    repair.sample(action='begin')
    repair.sample(ticks=120)
    repair.sample(ticks=60, rival_turn=True, expect={'projectiles': 1})
    repair.sample(ticks=30, expect={'player_damage_min': 3, 'player_damage_max': 3})
    # A full retrace covers the actual struck arc without assuming its bucket.
    repair.draw('repair', [(math.cos(i * math.tau / 96) * .32,
                           -.75 + math.sin(i * math.tau / 96) * .32)
                          for i in range(97)], player_damage_min=3, player_damage_max=3,
                player_material_min=48.1)
    repair.sample(action='pause', expect={'paused': True})
    repair.sample(action='resume', expect={'paused': False})
    return {'waves': waves.value(), 'interrupted-wave': interrupted.value(),
            'scout-orders': scout.value(), 'local-repair': repair.value()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('godot')
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix='rithmatics-combat-poses-') as directory:
        root = Path(directory)
        results = {}
        traces = scenarios()
        for name, trace in traces.items():
            path = root / f'{name}.json'
            path.write_text(json.dumps(trace))
            baseline = run(args.godot, path)
            for fps in (30, 144):
                if baseline != run(args.godot, path, fps):
                    raise RuntimeError(f'{name}: cadence changed combat checkpoints/state at {fps} FPS')
            results[name] = baseline
            assert baseline['snapshot']['pending_stroke'] is None
            assert not baseline['snapshot']['pending_ai']
            print(f'{name}: identical fast/30/144 FPS; checkpoints={len(baseline["checkpoints"])}')
        # Drawing consumes chalk; advancing time, repair resolution and orders do not.
        checkpoints = results['waves']['checkpoints']
        assert checkpoints[1]['chalk'] == checkpoints[0]['chalk']
        assert checkpoints[2]['chalk'] < checkpoints[1]['chalk']
        assert checkpoints[3]['chalk'] == checkpoints[2]['chalk']
        assert checkpoints[4]['chalk'] < checkpoints[3]['chalk']
        assert checkpoints[5]['chalk'] == checkpoints[4]['chalk']
        assert sum(a['damage'] > 0 for a in results['waves']['snapshot']['rival']['defense']['arcs']) == 1
        interrupted = results['interrupted-wave']['checkpoints']
        assert interrupted[1]['chalk'] < interrupted[0]['chalk']  # Paid cancelled deposition is retained.
        assert interrupted[2]['chalk'] == interrupted[1]['chalk']
        assert interrupted[3]['chalk'] < interrupted[2]['chalk']
        assert interrupted[4]['chalk'] == interrupted[3]['chalk']
        scouts = results['scout-orders']['checkpoints']
        assert scouts[1]['chalk'] < scouts[0]['chalk']
        assert all(c['chalk'] == scouts[1]['chalk'] for c in scouts[2:])
        assert scouts[1]['scout_positions'] == scouts[2]['scout_positions']
        assert scouts[4]['scout_positions'] != scouts[2]['scout_positions']
        repair = results['local-repair']['checkpoints']
        assert repair[3]['player_damage'] == repair[2]['player_damage'] == 3
        assert repair[3]['player_material'] > repair[2]['player_material']
        before, after = repair[2]['damaged_player_arcs'], repair[3]['damaged_player_arcs']
        assert len(before) == len(after) == 1
        assert before[0]['arc'] == after[0]['arc']
        assert before[0]['damage'] == after[0]['damage'] == 3
        assert after[0]['material'] > before[0]['material']
        assert repair[3]['chalk'] < repair[2]['chalk']
        assert repair[3]['chalk'] == repair[4]['chalk'] == repair[5]['chalk']

        # Reject malformed controls before playback, and never finish a contact for a control.
        invalid = []
        for field, value in [('tool', 'laser'), ('tool', 0), ('action', 'ask_sera'),
                             ('action', 'unknown'), ('ticks', 0), ('ticks', 121),
                             ('ticks', True), ('ticks', 1.5), ('rival_turn', 1),
                             ('typo', 'saw')]:
            trace = Trace()
            trace.sample(**{field: value})
            invalid.append(trace.value())
        for field, value in [('tool', 'saw'), ('action', 'pause'), ('ticks', 1), ('rival_turn', True)]:
            trace = Trace()
            trace.sample(engaged=True, **{field: value})
            invalid.append(trace.value())
            trace = Trace()
            trace.sample((0, -.75), True)
            trace.sample(**{field: value})  # Disengagement on the control itself is insufficient.
            invalid.append(trace.value())
        invalid_action = Trace()
        invalid_action.sample(action='begin')  # No completed defense: authority must reject.
        invalid.append(invalid_action.value())
        legacy_control = Trace()
        legacy_control.sample(tool='saw')
        legacy_control = legacy_control.value()
        legacy_control['version'] = 1
        invalid.append(legacy_control)
        too_many_ticks = Trace()
        for _ in range(301): too_many_ticks.sample(ticks=120)
        invalid.append(too_many_ticks.value())
        too_many_controls = Trace()
        for _ in range(1025): too_many_controls.sample(tool='circle')
        invalid.append(too_many_controls.value())
        bad_expect = Trace()
        bad_expect.sample(expect={'player_damage_min': -1})
        invalid.append(bad_expect.value())
        for index, trace in enumerate(invalid):
            path = root / f'invalid-{index}.json'
            path.write_text(json.dumps(trace))
            run(args.godot, path, success=False)
        # One visual-mode invocation proves failures exit without the fast/exit shortcuts.
        run(args.godot, path, success=False, plain=True)
        print(f'{len(invalid) + 1} malformed/unsafe controls and budget failures rejected')
        print('RITHMATICS_COMBAT_POSE_TESTS_OK')


if __name__ == '__main__':
    main()
