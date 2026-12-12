#!/usr/bin/env python3
"""Prepare v13/v5 support/ownership diagnostics offline. No credential loading or live mode."""
import argparse
import json
from pathlib import Path
import evaluate_subq as transport

ROOT=Path(__file__).resolve().parent.parent

def prepare(output):
    output.mkdir(parents=True,exist_ok=False)
    host=next(line.split(': ',1)[1] for line in transport.run('rustc','-vV').decode().splitlines() if line.startswith('host: '))
    lines=transport.run('cargo','build','--offline','--locked','--target',host,'--message-format=json',
        '-p','ai_worker','--example','dialogue_evidence_fixture','--example','request_fixture','--example','subq_eval')
    tools={}
    for line in lines.splitlines():
        item=json.loads(line)
        if item.get('reason')=='compiler-artifact' and item.get('executable') and item['target']['kind']==['example']:
            name=item['target']['name'];p=Path(item['executable'])
            tools[name]={'path':str(p),'sha256':transport.sha(p.read_bytes())}
    cases=json.loads(transport.invoke(tools,'dialogue_evidence_fixture'))
    report={'experiment':'dialogue-evidence-v1-offline','source_commit':transport.run('git','rev-parse','HEAD').decode().strip(),
        'source_dirty':bool(transport.run('git','status','--porcelain').strip()),'tools':tools,
        'driver_sha256':transport.sha(Path(__file__).read_bytes()),'provider_calls':0,
        'scope':cases['scope'],'cases':[],'memory':[]}
    for row in cases['cases']:
        directory=output/row['case'];directory.mkdir()
        for key in ['generation_job','review_job']:
            (directory/(key+'.json')).write_bytes(transport.encoded(row[key]))
        generation=json.loads(transport.invoke(tools,'request_fixture',directory/'generation_job.json',transport.SAVANT))
        review=json.loads(transport.invoke(tools,'request_fixture',directory/'review_job.json',transport.SAVANT))
        atomic=json.loads(transport.invoke(tools,'request_fixture',directory/'review_job.json',transport.SNAP,'--typesafe-review'))
        report['cases'].append({**row,'generation_request':transport.savant(generation),'chat_review_request':transport.savant(review),'atomic_review_request':atomic})
    transport.invoke(tools,'subq_eval','memory-owned-v2',output/'memory')
    for count in [8,16]:
        data=transport.read(output/'memory'/f'memory-{count}.json')
        assert data['projection_version']=='player-owned-memory-v2'
        props={k:{'type':'boolean' if type(v) is bool else 'integer'} for k,v in data['truth'].items()}
        props['reply']={'type':'string','maxLength':240}
        for kind in ['compact','events']:
            context={'accepted_player_memory':data['truth']} if kind=='compact' else {'visible_events':data['visible_events']}
            context['projection_version']=data['projection_version']
            body=transport.savant({'messages':[{'role':'system','content':"You are Sera (Rival), addressing the human Player. I/me/my means Sera, you/your means Player. All win/loss counts and player_diameter_bracing_learned describe Player. Rows containing a TechniqueLearned event have a learner field naming the learner. No evidence establishes Sera learning a technique. Completed encounters include concessions; breached player losses exclude them. Return the six memory fields and a short grounded in-character reply; do not invent events or rewards."},
                {'role':'user','content':json.dumps(context,separators=(',',':'))}],
                'response_format':{'type':'json_schema','json_schema':{'name':'owned_player_memory','strict':True,
                    'schema':{'type':'object','properties':props,'required':list(props),'additionalProperties':False}}}})
            report['memory'].append({'case':f'{count}-{kind}','projection_version':data['projection_version'],'truth':data['truth'],'request':body})
    transport.save(output/'report.json',report,True)
    print(output/'report.json')

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output',type=Path,required=True,help='fresh directory')
    args=parser.parse_args();prepare(args.output.resolve())

if __name__=='__main__':main()
