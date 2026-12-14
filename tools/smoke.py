#!/usr/bin/env python3
"""Fail on Godot script/runtime errors even when the engine exits with status zero."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser()
parser.add_argument('godot', help='path to Godot (tested 4.6.3 and 4.7.2)')
args = parser.parse_args()
root = Path(__file__).resolve().parent.parent
with tempfile.TemporaryDirectory(prefix='rithmatics-smoke-') as directory:
    save = Path(directory) / 'progression.json'
    expected = None
    campaign_expected = None
    conversation_expected = None
    conversation_save = Path(str(save) + ".conversation.json")
    campaign_save = Path(str(save) + ".campaign.json")
    for options in [['--editor', '--import', '--quit'], ['--', '--smoke', f'--smoke-save={save}'], ['--', '--training-smoke'],
                    ['--script', 'res://scripts/reopen_probe.gd', '--', str(save)],
                    ['--script', 'res://scripts/reopen_probe.gd', '--', str(campaign_save)],
                    ['--script', 'res://scripts/reopen_probe.gd', '--', str(conversation_save)]]:
        result = subprocess.run([args.godot, '--headless', '--path', str(root / 'godot'), *options],
                            cwd=root, text=True, capture_output=True, timeout=90)
        output = result.stdout + result.stderr
        print('\n'.join(line for line in output.splitlines()
                        if not line.startswith(('RITHMATICS_RESTART_EXPECTED ', 'RITHMATICS_REOPEN_OK ', 'RITHMATICS_CAMPAIGN_EXPECTED ', 'RITHMATICS_CONVERSATION_EXPECTED '))))
        if result.returncode or 'ERROR:' in output or 'SCRIPT ERROR:' in output:
            raise SystemExit('Godot import/smoke failed; inspect output above')
        if '--training-smoke' in options and 'RITHMATICS_TRAINING_OK' not in output:
            raise SystemExit('Godot did not reach the training lifecycle gate')
        if '--smoke' in options and any(marker not in output for marker in
                                       ['RITHMATICS_SMOKE_OK', 'RITHMATICS_PROGRESSION_OK', 'RITHMATICS_GUIDED_DIALOGUE_OK', 'RITHMATICS_REVIEWED_DIALOGUE_OK', 'RITHMATICS_LOADOUT_OK', 'RITHMATICS_SIMPLE_BOUNDARY_OK', 'RITHMATICS_SPATIAL_MENU_OK', 'RITHMATICS_TRACKING_PAUSE_OK', 'RITHMATICS_ARC_INSPECTION_OK', 'RITHMATICS_SLATE_PLACEMENT_OK', 'RITHMATICS_DIALOGUE_RECOVERY_OK', 'RITHMATICS_ENGAGEMENT_OK', 'RITHMATICS_SOURCE_BINDING_OK', 'RITHMATICS_CAMPAIGN_DIALOGUE_OK', 'RITHMATICS_RIVAL_CONVERSATION_OK']):
            raise SystemExit('Godot did not reach the complete smoke-test gate')
        if '--smoke' in options:
            rows = [line.removeprefix('RITHMATICS_RESTART_EXPECTED ') for line in output.splitlines()
                    if line.startswith('RITHMATICS_RESTART_EXPECTED ')]
            if len(rows) != 1:
                raise SystemExit('Missing or duplicate native restart baseline')
            expected = json.loads(rows[0])
            if (expected['memory']['encounters'] != 1 or expected['memory']['player_wins'] != 1
                    or expected['apprenticeship']['diameter_bracing'] is None
                    or expected['braces'] != 1 or expected['phase'] != 'Dueling'
                    or not 0 < expected['player']['chalk'] < 20000
                    or expected['pending_ai'] or expected['pending_stroke'] is not None):
                raise SystemExit('Restart baseline lacks earned outcome, paid learned rematch or clean pending work')
            save_bytes = save.read_bytes()
            rows = [line.removeprefix('RITHMATICS_CAMPAIGN_EXPECTED ') for line in output.splitlines() if line.startswith('RITHMATICS_CAMPAIGN_EXPECTED ')]
            if len(rows) != 1:
                raise SystemExit('Missing campaign restart baseline')
            campaign_expected = json.loads(rows[0])
            source = campaign_expected['dialogue_source']
            memory = source['evidence']['accepted_memory']
            if (source['catalog_version'] != 'dialogue-evidence-v3' or memory['completed_encounters'] != 2
                    or memory['player_wins'] != 1 or memory['player_concessions'] != 1
                    or memory['current_encounter'] != 3 or memory['learning_event']['value']['source']['encounter'] != 1
                    or campaign_expected['pending_ai']):
                raise SystemExit('Campaign baseline lacks sourced accepted history')
            campaign_bytes = campaign_save.read_bytes()
            rows = [line.removeprefix('RITHMATICS_CONVERSATION_EXPECTED ') for line in output.splitlines() if line.startswith('RITHMATICS_CONVERSATION_EXPECTED ')]
            if len(rows) != 1:
                raise SystemExit('Missing explicit conversation restart baseline')
            conversation_expected = json.loads(rows[0])
            source = conversation_expected['dialogue_source']
            evidence = source['evidence']['conversation']
            learning = evidence['anchor']['value']['Learning']['source']
            if (source['catalog_version'] != 'dialogue-evidence-v4' or evidence['intent'] != 'Rematch'
                    or evidence['phase'] != 'Preparing' or evidence['paused']
                    or learning['encounter'] != 1 or learning['breached_arc'] != 36
                    or conversation_expected['memory']['encounters'] != 1
                    or conversation_expected['apprenticeship']['diameter_bracing'] is None
                    or conversation_expected['pending_ai']):
                raise SystemExit('Conversation baseline lacks actual Study/rematch anchor and pause state')
            conversation_bytes = conversation_save.read_bytes()


        if '--script' in options:
            rows = [line.removeprefix('RITHMATICS_REOPEN_OK ') for line in output.splitlines()
                    if line.startswith('RITHMATICS_REOPEN_OK ')]
            if str(conversation_save) in options:
                baseline, check_path, check_bytes = conversation_expected, conversation_save, conversation_bytes
            elif str(campaign_save) in options:
                baseline, check_path, check_bytes = campaign_expected, campaign_save, campaign_bytes
            else:
                baseline, check_path, check_bytes = expected, save, save_bytes
            if len(rows) != 1 or baseline is None or json.loads(rows[0]) != baseline:
                raise SystemExit('Fresh Godot process did not restore the exact native snapshot')
            if check_path.read_bytes() != check_bytes:
                raise SystemExit('Fresh Godot process unexpectedly rewrote accepted history')
            if str(conversation_save) in options:
                print('RITHMATICS_CONVERSATION_RESTART_OK: exact accepted reflection/rematch source restored')
                continue
            print('RITHMATICS_CAMPAIGN_RESTART_OK: exact sourced dialogue snapshot restored' if str(campaign_save) in options else 'RITHMATICS_PROCESS_RESTART_OK: earned breach, learned bracing, paid rematch and full snapshot match')

    # Conflicting profile flags must fail before any ordinary player journal opens.
    invalid = subprocess.run([args.godot, '--headless', '--path', str(root / 'godot'), '--',
                              '--rival-conversation', '--campaign-dialogue', '--pose-replay-fast'],
                             cwd=root, text=True, capture_output=True, timeout=30)
    if invalid.returncode == 0 or 'Choose --rival-conversation or the older --campaign-dialogue' not in invalid.stdout + invalid.stderr:
        raise SystemExit('Conflicting conversation profile flags did not fail closed')

    profile_replay = subprocess.run([args.godot, '--headless', '--path', str(root / 'godot'), '--',
                                    '--rival-conversation', '--pose-replay=' + str(root / 'fixtures/poses/circle.json'), '--pose-replay-fast'],
                                   cwd=root, text=True, capture_output=True, timeout=30)
    profile_output = profile_replay.stdout + profile_replay.stderr
    if profile_replay.returncode or 'ERROR:' in profile_output or 'RITHMATICS_POSE_REPLAY_OK ' not in profile_output:
        raise SystemExit('Conversation flag did not launch with isolated replay')
