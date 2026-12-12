#!/usr/bin/env python3
"""Owner-authorized 46-call support/ownership diagnostic. Default is offline preparation."""
import argparse
import copy
import json
import os
from pathlib import Path
import shutil
import subprocess
import evaluate_subq as base
import prepare_dialogue_evidence as fixtures

ROOT=base.ROOT
LEDGER=ROOT/'build/evaluations/dialogue-evidence-v1-allowance'
LIMIT=46

def canonical(value):
    return base.sha(json.dumps(value,sort_keys=True,separators=(',',':')).encode())

def verify_receipt(data):
    receipt=base.read(ROOT/'fixtures/ai/dialogue-evidence-prepared-v1.json')
    assert len(data['cases'])==24 and len(data['memory'])==4
    for kind,keys in [('cases',['generation_job','review_job','generation_request','chat_review_request','atomic_review_request']),('memory',['request'])]:
        rows={row['case']:row for row in receipt[kind]}
        if set(rows)!={row['case'] for row in data[kind]}:raise base.IntegrityError('Case set changed')
        for row in data[kind]:
            expected=rows[row['case']]
            for key in keys:
                digest=expected['request_sha256'] if kind=='memory' else expected['sha256'][key]
                if canonical(row[key])!=digest:raise base.IntegrityError('Prepared contract bytes changed')
            if kind=='cases' and row['expected_supported']!=expected['expected_supported']:raise base.IntegrityError('Label changed')
            if kind=='memory' and row['truth']!=expected['truth']:raise base.IntegrityError('Memory truth changed')

def prepare(output):
    output.mkdir(parents=True,exist_ok=False)
    fixtures.prepare(output/'inputs')
    data=base.read(output/'inputs/report.json');verify_receipt(data)
    t=data['tools'];host=base.run('rustc','-vV').decode().split('host: ')[1].splitlines()[0]
    lines=base.run('cargo','build','--offline','--locked','--target',host,'--message-format=json','-p','state_local','--example','evidence_chain')
    for line in lines.splitlines():
        row=json.loads(line)
        if row.get('reason')=='compiler-artifact' and row.get('executable') and row['target']['name']=='evidence_chain':
            p=Path(row['executable']);t['evidence_chain']={'path':str(p),'sha256':base.sha(p.read_bytes())}
    private=output/'executables';private.mkdir()
    for name,row in t.items():
        dest=private/name;shutil.copyfile(row['path'],dest);dest.chmod(0o500);row['path']=str(dest)
    generations=[];seen=set()
    for row in data['cases']:
        digest=canonical(row['generation_job'])
        if digest in seen:continue
        seen.add(digest)
        d=output/'chains'/row['case'];d.mkdir(parents=True)
        base.invoke(t,'evidence_chain','prepare',d/'history.json',row['case'])
        if base.read(d/'job.json')!=row['generation_job']:raise base.IntegrityError('Authority fixture differs from prepared generation')
        generations.append({'case':row['case'],'directory':str(d),'job_sha256':base.sha((d/'job.json').read_bytes())})
    if len(generations)!=9:raise base.IntegrityError('Expected nine unique contexts')
    plan={'experiment':'dialogue-evidence-live-v1','source_commit':base.run('git','rev-parse','HEAD').decode().strip(),
          'source_dirty':bool(base.run('git','status','--porcelain').strip()),'driver_sha256':base.sha(Path(__file__).read_bytes()),
          'transport_sha256':base.sha(Path(base.__file__).read_bytes()),'tools':t,'data':data,'generations':generations,
          'limits':{'requests':46,'retries':0,'warmups':0,'http_seconds':45,'guard_usd':20,'max_request_bytes':base.MAX_BODY},
          'policy':'24 Snap authored reviews; nine unique Savant generations with at most one Snap review each; four owned-memory probes. No revision/retry. Timeouts/429/5xx unavailable; auth/credit/integrity terminal. New single-use ledger; old allowances untouched.'}
    base.save(output/'plan.json',plan,True)
    (output/'plan.sha256').write_text(base.sha((output/'plan.json').read_bytes())+'\n')
    print(output/'plan.json')

class Live(base.Live):
    """Reuse the reviewed one-attempt transport, with a distinct claim and tighter scope."""
    def __init__(self,prepared,output,key):
        p=base.read(prepared/'plan.json');self.plan=p;self.tools=p['tools'];self.key=key
        if (prepared/'plan.sha256').read_text().strip()!=base.sha((prepared/'plan.json').read_bytes()):raise base.IntegrityError('Plan hash mismatch')
        if p['source_dirty'] or p['source_commit']!=base.run('git','rev-parse','HEAD').decode().strip() or base.run('git','status','--porcelain').strip():raise base.IntegrityError('Requires exact clean prepared source')
        if p['driver_sha256']!=base.sha(Path(__file__).read_bytes()) or p['transport_sha256']!=base.sha(Path(base.__file__).read_bytes()):raise base.IntegrityError('Driver changed')
        base.verify_tools(self.tools);verify_receipt(p['data'])
        if len(p['generations'])!=9:raise base.IntegrityError('Generation scope changed')
        self.allowed={f'authored-{r["case"]}' for r in p['data']['cases']}|{f'{stage}-{r["case"]}' for r in p['generations'] for stage in ['generation','review']}|{f'memory-{r["case"]}' for r in p['data']['memory']}
        if len(self.allowed)!=LIMIT:raise base.IntegrityError('Attempt scope changed')
        for row in p['generations']:
            if base.sha((Path(row['directory'])/'job.json').read_bytes())!=row['job_sha256']:raise base.IntegrityError('Job changed')
        output.mkdir(parents=True,exist_ok=False);self.output=output;self.ledger=LEDGER
        base.durable_mkdir(self.ledger)
        # This flag only selects the existing no-retry transient-unavailability policy.
        # It does not continue or carry receipts from any previous assessment.
        self.continuation=True;self.previous={}
        self.report={'experiment':p['experiment'],'source_commit':p['source_commit'],'plan_sha256':base.sha((prepared/'plan.json').read_bytes()),
                     'limits':p['limits'],'policy':p['policy'],'status':'running','reservations':0,'reserved_guard_usd':0,'calls':[],
                     'authored_reviews':[],'dialogue':[],'memory':[],
                     'scope':'Authored development data, accepted synthetic states. Direct HTTP latency. No hardware or default promotion.'}
        base.save(self.ledger/'claim.json',{'plan_sha256':self.report['plan_sha256'],'max_attempts':LIMIT},True);self.persist()
    def call(self,name,body):
        if name not in self.allowed or self.report['reservations']>=LIMIT or any(r['case']==name for r in self.report['calls']):raise base.IntegrityError('Unapproved or repeated attempt')
        return super().call(name,body)

def execute(state):
    p=state.plan;t=state.tools
    for row in p['data']['cases']:
        job=state.output/(row['case']+'-review.json');base.save(job,row['review_job'],True)
        if base.request(t,job,'atomic')!=row['atomic_review_request']:raise base.IntegrityError('Authored request changed')
        response=state.call('authored-'+row['case'],row['atomic_review_request'])
        item={'case':row['case'],'expected_supported':row['expected_supported']}
        try:
            result=state.parse('atomic',job,response);item.update(result=result,supported=result['output']['DialogueAssessment']['verdict']=='Supported')
        except (ValueError,subprocess.SubprocessError,KeyError,IndexError):item.update(supported=None,unavailable=True)
        state.report['authored_reviews'].append(item);state.persist()
    for row in p['generations']:
        d=Path(row['directory']);job_path=d/'job.json'
        item={'case':row['case'],'stages':[]};state.report['dialogue'].append(item)
        for stage in ['generation','review']:
            job=base.read(job_path);mode='chat' if stage=='generation' else 'atomic'
            if job['kind']!=('Dialogue' if stage=='generation' else 'DialogueReview'):raise base.IntegrityError('Wrong chain stage')
            body=base.request(t,job_path,mode)
            response=state.call(stage+'-'+row['case'],body)
            try:result=state.parse(mode,job_path,response)
            except (ValueError,subprocess.SubprocessError,KeyError,IndexError):
                item['unavailable']=True;state.persist();break
            result_path=d/(stage+'-result.json');base.save(result_path,result,True)
            base.invoke(t,'evidence_chain','apply',d/'history.json',result_path)
            accepted=base.read(d/'accepted.json');item['stages'].append({'job':job,'result':result});item['accepted']=accepted;state.persist()
            if stage=='generation':
                pending=accepted['pending']
                if len(pending)!=1 or pending[0]['kind']!='DialogueReview':raise base.IntegrityError('Generation did not queue one review')
                job_path=d/'review-job.json';base.save(job_path,pending[0],True)
            # Rejection may queue a revision, but this allowance never executes it.
    for row in p['data']['memory']:
        response=state.call('memory-'+row['case'],row['request']);item={'case':row['case'],'truth':row['truth']}
        try:
            choice=response['choices'][0]
            if choice['finish_reason']!='stop' or choice['message'].get('refusal'):raise ValueError('Incomplete/refused')
            answer=json.loads(choice['message']['content'])
            if not isinstance(answer,dict) or set(answer)!=set(row['truth'])|{'reply'} or not isinstance(answer['reply'],str) or not 1<=len(answer['reply'])<=240:raise ValueError('Memory shape')
            item.update(answer=answer,matches=all(type(answer.get(k)) is type(v) and answer.get(k)==v for k,v in row['truth'].items()))
        except (ValueError,KeyError,IndexError,TypeError):item.update(matches=False,unavailable=True)
        state.report['memory'].append(item);state.persist()
    state.report['status']='completed';state.persist()

def live(prepared,output,key):
    state=Live(prepared,output,key)
    try:execute(state)
    except Exception:
        if state.report['status']=='running':state.report['status']='stopped_after_local_failure'
        state.persist();raise RuntimeError('Evaluation stopped; preserve allowance and inspect safe report') from None
    print(output/'report.json')

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--prepared',type=Path);parser.add_argument('--live',action='store_true');args=parser.parse_args()
    if not args.live:
        if args.prepared:parser.error('--prepared requires --live')
        prepare(args.output.resolve());return
    if not args.prepared:parser.error('--live requires --prepared')
    key=os.environ.get('SUBQ_API_KEY','').strip()
    if not key:parser.error('Set SUBQ_API_KEY in host environment only')
    live(args.prepared.resolve(),args.output.resolve(),key)
if __name__=='__main__':main()
