#!/usr/bin/env python3
"""Offline v14/v6 future-support cases and event-derived memory narration. No live mode."""
import argparse
import json
from pathlib import Path
import evaluate_subq as base
ROOT=base.ROOT

def prepare(output):
    output.mkdir(parents=True,exist_ok=False)
    host=base.run('rustc','-vV').decode().split('host: ')[1].splitlines()[0]
    lines=base.run('cargo','build','--offline','--locked','--target',host,'--message-format=json','-p','ai_worker','--example','dialogue_evidence_fixture','--example','subq_eval','--example','request_fixture')
    t={}
    for line in lines.splitlines():
        row=json.loads(line)
        if row.get('reason')=='compiler-artifact' and row.get('executable') and row['target']['kind']==['example']:
            p=Path(row['executable']);t[row['target']['name']]={'path':str(p),'sha256':base.sha(p.read_bytes())}
    fixture=json.loads(base.invoke(t,'dialogue_evidence_fixture','--grounded'))
    report={'experiment':'grounded-memory-offline-v1','source_commit':base.run('git','rev-parse','HEAD').decode().strip(),
            'source_dirty':bool(base.run('git','status','--porcelain').strip()),'driver_sha256':base.sha(Path(__file__).read_bytes()),
            'host_target':host,'tools':t,'provider_calls':0,'scope':'Authored development cases over accepted synthetic states; no held-out quality or native/default promotion. Memory replies are proposals, not authoritative state.', 'cases':[], 'memory':[]}
    for row in fixture['cases']:
        d=output/row['case'];d.mkdir()
        for key in ['generation_job','review_job']:base.save(d/(key+'.json'),row[key],True)
        generation=base.request(t,d/'generation_job.json','chat');review=base.request(t,d/'review_job.json','atomic')
        chat_review=base.request(t,d/'review_job.json','chat')
        report['cases'].append({**row,'generation_request':generation,'atomic_review_request':review,'chat_review_request':chat_review})
    base.invoke(t,'subq_eval','memory-grounded-v3',output/'memory')
    for count in [8,16]:
        p=output/'memory'/f'memory-{count}.json';data=base.read(p)
        body=json.loads(base.invoke(t,'subq_eval','memory-request',p,base.SAVANT))
        report['memory'].append({'case':f'{count}-compact','summary':data['summary'],'request':base.savant(body)})
    base.save(output/'report.json',report,True);print(output/'report.json')

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args();prepare(args.output.resolve())
if __name__=='__main__':main()
