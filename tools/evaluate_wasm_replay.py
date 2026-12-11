#!/usr/bin/env python3
"""Compare the pinned core natively and in installed Node's WebAssembly engine, offline."""
import argparse
import hashlib
import json
from pathlib import Path
import platform
import subprocess

parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--require-match',action='store_true',help='write evidence, then fail if values or serialized output differ')
parser.add_argument('--output',type=Path,required=True,help='fresh directory')
args=parser.parse_args()
root=Path(__file__).resolve().parent.parent
output=args.output.resolve();output.mkdir(parents=True,exist_ok=False)
manifest=root/'experiments/wasm-replay/Cargo.toml'
fixtures=json.loads((root/'fixtures/strokes.json').read_text())
strokes={row['id']:row['points'] for row in fixtures['strokes']}
def cmd(actor,command):return {'actor':actor,'command':command}
def draw(tool,points):return cmd('Player',{'Draw':{'tool':tool,'points':points}})
def advance(ticks):return cmd('System',{'Advance':{'ticks':ticks}})
def rival(tactic):return cmd('Rival',{'RivalPlan':{'tactic':tactic}})
def chunks(stroke_id,points,size=64):
    rows=[cmd('Player',{'StrokeChunk':{'stroke_id':stroke_id,'tool':'Circle','index':i//size,'points':points[i:i+size],'finish':False}}) for i in range(0,len(points),size)]
    rows.append(cmd('Player',{'StrokeChunk':{'stroke_id':stroke_id,'tool':'Circle','index':len(rows),'points':[],'finish':True}}))
    return rows
circle=strokes['closed-circle']
streamed=chunks(1,circle)+[draw('Brace',strokes['diameter']),cmd('Player','StartTrainingDuel'),advance(120),advance(60),rival('PressureBrace'),advance(42),draw('Repair',circle)]
interrupted=[chunks(1,circle)[0],cmd('Player',{'StrokeChunk':{'stroke_id':1,'tool':'Circle','index':2,'points':circle[64:80],'finish':False}}),cmd('Player',{'CancelStroke':{'stroke_id':1}})]+chunks(2,circle,32)
progression=[cmd('Player','BeginApprenticeship'),draw('Circle',circle),cmd('Player','StartTrainingDuel'),advance(120),advance(60)]
for _ in range(5):progression += [rival('ProbeWeakArc'),advance(120),advance(120)]
progression += [cmd('Player',{'StudyBreach':{'encounter':1}}),cmd('Player',{'StudyBreach':{'encounter':1}}),cmd('Player','Rematch'),draw('Circle',circle),draw('Brace',strokes['diameter'])]
combat=[draw('Circle',circle),draw('Chalkling',strokes['chalkling-sketch']),cmd('Player','StartTrainingDuel'),draw('RoundWave',strokes['round-wave']),advance(120),advance(60),rival('SendChalkling'),advance(120),advance(120),draw('SawWave',strokes['saw-wave']),advance(42),rival('PressureBrace'),advance(42)]
trace={'version':1,'ruleset':fixtures['ruleset'],'cases':[{'name':name,'commands':commands} for name,commands in [('streamed-defense-repair',streamed),('interruption',interrupted),('progression',progression),('scouts-waves',combat)]]}
trace_path=output/'trace.json';trace_path.write_text(json.dumps(trace,separators=(',',':'))+'\n')
source_commit=subprocess.check_output(['git','rev-parse','HEAD'],cwd=root,text=True).strip()
source_dirty=bool(subprocess.check_output(['git','status','--porcelain'],cwd=root))
subprocess.run(['cargo','build','--manifest-path',str(manifest),'--locked','--offline'],cwd=root,check=True)
subprocess.run(['cargo','build','--manifest-path',str(manifest),'--target','wasm32-unknown-unknown','--locked','--offline'],cwd=root,check=True)
target=manifest.parent/'target'
with (output/'native.json').open('x') as stream:subprocess.run([str(target/'debug/wasm-replay-probe'),str(trace_path)],stdout=stream,check=True)
wasm=target/'wasm32-unknown-unknown/debug/wasm_replay_probe.wasm'
subprocess.run(['node',str(root/'tools/run_wasm_replay.mjs'),str(wasm),str(trace_path),str(output/'wasm.json')],check=True)
native=json.loads((output/'native.json').read_text());web=json.loads((output/'wasm.json').read_text())
for result in [native,web]:
    cases={case['name']:case for case in result['cases']}
    assert cases['streamed-defense-repair']['final']['player']['defense'] is not None
    steps=cases['interruption']['steps'];assert 'error' in steps[1]['result'] and steps[1]['state']==steps[0]['state']
    assert cases['progression']['final']['apprenticeship']['diameter_bracing'] is not None
    assert any('ProjectileLaunched' in event for step in cases['scouts-waves']['steps'] for event in step['result'].get('events',[]))
differences=[];counts={'numeric':0,'other':0};max_delta=0.0
def compare(a,b,path='$'):
    global max_delta
    if type(a) is dict and type(b) is dict:
        for key in sorted(set(a)|set(b)):
            if key not in a or key not in b:record(path+'.'+key,a.get(key),b.get(key),'other')
            else:compare(a[key],b[key],path+'.'+key)
    elif type(a) is list and type(b) is list:
        if len(a)!=len(b):record(path+'.length',len(a),len(b),'other')
        for i,(x,y) in enumerate(zip(a,b)):compare(x,y,path+f'[{i}]')
    elif a!=b:
        numeric=type(a) in (int,float) and type(b) in (int,float)
        if numeric:max_delta=max(max_delta,abs(a-b))
        record(path,a,b,'numeric' if numeric else 'other')
def record(path,a,b,kind):
    counts[kind]+=1
    if len(differences)<100:differences.append({'path':path,'native':a,'wasm':b,'kind':kind})
compare(native,web)
# Report decisions/resources separately; tiny coordinates must not hide changed acceptance/spending.
behavior=[]
for a,b in zip(native['cases'],web['cases']):
    steps=[]
    for index,(x,y) in enumerate(zip(a['steps'],b['steps'])):
        take=lambda row:{'error':row['result'].get('error'),'events':[e if isinstance(e,str) else next(iter(e)) for e in row['result'].get('events',[])],
                         'chalk':row['state']['player']['chalk'],'phase':row['state']['phase'],'revision':row['state']['revision']}
        if take(x)!=take(y):steps.append({'step':index,'native':take(x),'wasm':take(y)})
    behavior.append({'case':a['name'],'mismatches':steps})
report={'probe':'native-wasm-replay-v1','source_commit':source_commit,'source_dirty':source_dirty,'native_host':platform.platform(),
        'rust':subprocess.check_output(['rustc','-vV'],text=True),'node':subprocess.check_output(['node','--version'],text=True).strip(),
        'trace_sha256':hashlib.sha256(trace_path.read_bytes()).hexdigest(),'wasm_sha256':hashlib.sha256(wasm.read_bytes()).hexdigest(),
        'native_sha256':hashlib.sha256((output/'native.json').read_bytes()).hexdigest(),'wasm_output_sha256':hashlib.sha256((output/'wasm.json').read_bytes()).hexdigest(),
        'case_count':len(trace['cases']),'command_count':sum(len(case['commands']) for case in trace['cases']),
        'serialized_match':(output/'native.json').read_bytes()==(output/'wasm.json').read_bytes(),
        'exact_value_match':not any(counts.values()),'difference_counts':counts,'maximum_numeric_delta':max_delta,'first_differences':differences,
        'behavior':behavior,'behavior_match':not any(row['mismatches'] for row in behavior),
        'scope':'Recorded native host and Node WebAssembly on the same machine only; not SpacetimeDB runtime, multiplayer or universal cross-platform determinism.'}
(output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({key:report[key] for key in ['case_count','command_count','exact_value_match','difference_counts','maximum_numeric_delta','behavior_match']},sort_keys=True))
print(output/'report.json')

if args.require_match and not (report['exact_value_match'] and report['serialized_match'] and report['behavior_match']):
    raise SystemExit('Native/WASM mismatch: inspect the preserved report and outputs')
