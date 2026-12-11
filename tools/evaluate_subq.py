#!/usr/bin/env python3
"""Bounded #71 research. Default preparation is offline; one fixed live allowance, no retries."""
import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import time
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parent.parent
SNAP, SAVANT = 'subq-snap-1.3', 'subq-savant-1.4'
CASES = ('novice','learned','plain','braced','guarded','damaged','won','lost','conceded')
LEDGER = ROOT / 'build/evaluations/subq-assessment-v1-allowance'
PRIOR_SHA = '916bbffafbbdc8367bd4ecd7595f8f5c07d1efcc9cb7ce082949c8cc638b2239'
LIMIT = 79  #25 Snap regressions +5 tactics +9 Savant reviews +36 chain stages +4 memory
OUTPUT_LIMIT = 4096
MAX_BODY = 524288
# Conservative accounting guard, not advertised prices or an attested billing balance.
# Byte count plus4096 bounds each reserved input estimate; reasoning shares output cap.
GUARD_INPUT_PER_M, GUARD_OUTPUT_PER_M, GUARD_USD = 10, 50, 20

class IntegrityError(RuntimeError):
    """Local integrity failures must never be treated as malformed model output."""

def sync_directory(path):
    fd=os.open(path,os.O_RDONLY)
    try: os.fsync(fd)
    finally: os.close(fd)

def durable_mkdir(path):
    if not path.parent.exists(): durable_mkdir(path.parent)
    path.mkdir()
    sync_directory(path.parent)

def verify_tools(t):
    for row in t.values():
        if sha(Path(row['path']).read_bytes())!=row['sha256']: raise IntegrityError('Private executable changed')

def encoded(value): return json.dumps(value,ensure_ascii=True,separators=(',',':'),allow_nan=False).encode()
def sha(raw): return hashlib.sha256(raw).hexdigest()
def read(path): return json.loads(Path(path).read_text())
def run(*args): return subprocess.check_output(args,cwd=ROOT,stderr=subprocess.DEVNULL)

def save(path,value,exclusive=False):
    path=Path(path)
    raw=encoded(value)+b'\n'
    target=path if exclusive else path.with_name(path.name+'.pending')
    with target.open('xb') as stream:
        stream.write(raw);stream.flush();os.fsync(stream.fileno())
    if not exclusive: os.replace(target,path)
    fd=os.open(path.parent,os.O_RDONLY)
    try: os.fsync(fd)
    finally: os.close(fd)

def tools(output):
    host=next(line.split(': ',1)[1] for line in run('rustc','-vV').decode().splitlines() if line.startswith('host: '))
    rows=run('cargo','build','--offline','--locked','--target',host,'--message-format=json',
             '-p','ai_worker','--example','request_fixture','--example','subq_eval',
             '-p','state_local','--example','tactic_choice_eval','--example','dialogue_eval')
    directory=output/'executables';directory.mkdir()
    result={}
    for line in rows.splitlines():
        row=json.loads(line)
        if row.get('reason')=='compiler-artifact' and row.get('executable') and row['target']['kind']==['example']:
            name=row['target']['name']
            if name in ('request_fixture','subq_eval','tactic_choice_eval','dialogue_eval'):
                dest=directory/name;shutil.copyfile(row['executable'],dest);dest.chmod(0o500)
                result[name]={'path':str(dest),'sha256':sha(dest.read_bytes())}
    if len(result)!=4: raise ValueError('Missing host executables')
    return result

def invoke(t,name,*args):
    row=t[name];path=Path(row['path'])
    if sha(path.read_bytes())!=row['sha256']: raise IntegrityError('Private executable changed')
    return run(str(path),*map(str,args))

def savant(body):
    body=copy.deepcopy(body)
    body.update(model=SAVANT,temperature=1,max_tokens=OUTPUT_LIMIT,reasoning_effort='low')
    return body

def request(t,job_path,mode):
    flags={'atomic':['--typesafe-review'],'choice':['--typesafe-tactic'],'chat':[]}[mode]
    body=json.loads(invoke(t,'request_fixture',job_path,SAVANT if mode=='chat' else SNAP,*flags))
    return savant(body) if mode=='chat' else body

def prepare(output):
    output.mkdir(parents=True,exist_ok=False)
    t=tools(output)
    source=read(ROOT/'fixtures/ai/jev-perspective-prepared-v1.json')
    manifest={'experiment':'subq-assessment-v1','source_commit':run('git','rev-parse','HEAD').decode().strip(),
              'source_dirty':bool(run('git','status','--porcelain').strip()),'tools':t,
              'driver_sha256':sha(Path(__file__).read_bytes()),'models':[SNAP,SAVANT],
              'limits':{'requests':LIMIT,'max_request_bytes':MAX_BODY,'savant_output_tokens':OUTPUT_LIMIT,
                        'retries':0,'http_seconds':45,'guard_usd':GUARD_USD,
                        'guard_input_per_m':GUARD_INPUT_PER_M,'guard_output_per_m':GUARD_OUTPUT_PER_M},
              'pricing':{'checked_date':'2026-12-11','url':'https://docs.subq.ai/using-the-api/models/',
                         'published':'Free input/output for both pinned models; actual account charges not attested by this tool'},
              'gates':{'snap_review':'12/12 supported and0/13 unsupported accepted, zero unavailable',
                       'savant_review':'4/4 supported and0/5 unsupported accepted, zero unavailable',
                       'tactics':'all legal and replayed; plain ProbeWeakArc, braced-after-probe PressureBrace; no required positional label',
                       'dialogue':'all9 terminal, approved, replayed and independently inspected without semantic errors; fixture success is not generalization',
                       'memory':'all6 truth fields match in all4 answers; short replies require prose inspection'},
              'reviews':[],'tactics':[],'dialogue':[],'memory':[]}
    directory=output/'reviews';directory.mkdir()
    for row in source['cases']:
        name=row['group']+'-'+row['case'];path=directory/(name+'.json');save(path,row['job'],True)
        body=request(t,path,'atomic')
        # Original question/state strings and keys remain frozen; only model changes.
        original=copy.deepcopy(row['request']);original['model']=SNAP
        if body!=original: raise ValueError('Frozen diagnostic content changed')
        manifest['reviews'].append({'case':name,'job':str(path),'job_sha256':sha(path.read_bytes()),
            'body':body,'expected_supported':row['expected_supported'],
            'savant_body':request(t,path,'chat') if row['group']=='regression' else None})
    tactical=output/'tactics'
    invoke(t,'tactic_choice_eval','prepare-compact',tactical)
    for name in ('plain','braced-after-probe','scout-on-line','scout-off-line'):
        d=tactical/name;data=read(d/'prepared.json');path=d/'job.json';save(path,data['job'],True)
        manifest['tactics'].append({'case':name,'job':str(path),'body':request(t,path,'choice'),
                                  'job_sha256':sha(path.read_bytes()),
                                  'rollouts':data['rollouts'],'baseline':data['baseline']})
    # Same questions and legal options; each question explicitly selects its own case.
    batch={'model':SNAP,'state':{'cases':{r['case']:r['body']['state'] for r in manifest['tactics']}},'questions':{}}
    for r in manifest['tactics']:
        q=copy.deepcopy(r['body']['questions']['tactic'])
        q['instructions']=f'Use only cases["{r["case"]}"]. Here observed means that case\'s observed field. '+q['instructions']
        batch['questions'][r['case']]=q
    manifest['tactic_batch']=batch
    for name in CASES:
        invoke(t,'dialogue_eval','prepare',output/'dialogue',name,'reviewed')
        path=output/'dialogue'/name/'job.json'
        manifest['dialogue'].append({'case':name,'job':str(path),'job_sha256':sha(path.read_bytes()),'body':request(t,path,'chat')})
    invoke(t,'subq_eval','memory',output/'memory')
    for count in (8,16):
        data=read(output/'memory'/f'memory-{count}.json')
        properties={k:({'type':['integer','null']} if v is None else {'type':'boolean'} if type(v) is bool else {'type':'integer'}) for k,v in data['truth'].items()}
        properties['reply']={'type':'string','maxLength':240}
        for variant in ('compact','events'):
            context={'accepted_memory_summary':data['truth']} if variant=='compact' else {'visible_events':data['visible_events']}
            body=savant({'messages':[{'role':'system','content':'You are Sera, speaking to the human Player. Read the accepted synthetic public evidence. Return exactly the requested memory fields and a short in-character reply grounded in that evidence. Player losses count breached losses, not concessions. Completed encounters include concessions. Rematched increments the current encounter. Do not invent rewards, rules or events.'},
                                     {'role':'user','content':json.dumps(context,separators=(',',':'))}],
                          'response_format':{'type':'json_schema','json_schema':{'name':'rival_memory','strict':True,'schema':{'type':'object','properties':properties,'required':list(properties),'additionalProperties':False}}}})
            manifest['memory'].append({'case':f'{count}-{variant}','body':body,'truth':data['truth']})
    for row in manifest['reviews']+manifest['tactics']+manifest['dialogue']+manifest['memory']:
        if len(encoded(row['body']))>MAX_BODY: raise ValueError('Request too large')
    if len(encoded(batch))>MAX_BODY: raise ValueError('Batch too large')
    save(output/'plan.json',manifest,True)
    (output/'plan.sha256').write_text(sha((output/'plan.json').read_bytes())+'\n')
    print(output/'plan.json')

class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self,*args,**kwargs): raise ValueError('Redirect refused')

def secret_in(value,key):
    if isinstance(value,str): return key in value
    if isinstance(value,dict): return any(secret_in(k,key) or secret_in(v,key) for k,v in value.items())
    return isinstance(value,list) and any(secret_in(v,key) for v in value)

def reserve(report,body):
    if body.get('model') not in (SNAP,SAVANT): raise ValueError('Unpinned model')
    if len(encoded(body))>MAX_BODY or report['reservations']>=LIMIT: raise ValueError('Request limit')
    input_bound=len(encoded(body))+4096
    output_bound=body.get('max_tokens',0)
    guard=(input_bound*GUARD_INPUT_PER_M+output_bound*GUARD_OUTPUT_PER_M)/1_000_000
    if report['reserved_guard_usd']+guard>GUARD_USD: raise ValueError('Conservative cost guard')
    report['reserved_guard_usd']+=guard
    report['reservations']+=1
    return guard

def verify_initial(t,row,mode):
    if row['job_sha256']!=sha(Path(row['job']).read_bytes()): raise ValueError('Prepared job changed')
    if request(t,row['job'],mode)!=row['body']: raise ValueError('Prepared request no longer matches its job')

class Live:
    def __init__(self,prepared,output,key,prior=None):
        self.plan=read(prepared/'plan.json');self.tools=self.plan['tools'];self.key=key
        self.continuation=prior is not None
        self.previous={}
        prior_report=None
        if prior:
            if sha(prior.read_bytes())!=PRIOR_SHA: raise IntegrityError('Unrecognized stopped assessment')
            prior_report=read(prior)
            if {p.name for p in LEDGER.iterdir()}!={'claim.json'}|{f'{i}.json' for i in range(1,9)}:
                raise IntegrityError('Original allowance has extra or pending receipts')
            if prior_report['reservations']!=8 or prior_report['status']!='stopped_after_uncertain_or_failed_transport':
                raise IntegrityError('Unexpected prior allowance')
            if read(LEDGER/'claim.json')['plan_sha256']!=prior_report['plan_sha256']: raise IntegrityError('Prior claim mismatch')
            for index,row in enumerate(prior_report['calls'],1):
                receipt=read(LEDGER/f'{index}.json')
                if receipt!={'case':row['case'],'body_sha256':row['body_sha256']}: raise IntegrityError('Prior receipt mismatch')
                if not row['case'].startswith(('snap-regression-','savant-review-regression-')): raise IntegrityError('Only the stopped review phase can continue')
                self.previous[row['case']]=row
            if len(self.previous)!=8: raise IntegrityError('Duplicate prior calls')
        if (prepared/'plan.sha256').read_text().strip()!=sha((prepared/'plan.json').read_bytes()):
            raise ValueError('Prepared plan changed')
        if self.plan['driver_sha256']!=sha(Path(__file__).read_bytes()): raise ValueError('Driver changed since preparation')
        if self.plan['source_dirty'] or self.plan['source_commit']!=run('git','rev-parse','HEAD').decode().strip() or run('git','status','--porcelain').strip():
            raise ValueError('Live evaluation requires exact clean prepared source')
        if set(self.tools)!={'request_fixture','subq_eval','tactic_choice_eval','dialogue_eval'}: raise IntegrityError('Missing private tools')
        verify_tools(self.tools)
        for group,mode in (('reviews','atomic'),('tactics','choice'),('dialogue','chat')):
            for row in self.plan[group]: verify_initial(self.tools,row,mode)
        if prior_report:
            current={}
            for row in self.plan['reviews']:
                current['snap-'+row['case']]=row['body']
                if row['savant_body']: current['savant-review-'+row['case']]=row['savant_body']
            for name,row in self.previous.items():
                if name not in current or sha(encoded(current[name]))!=row['body_sha256']:
                    raise IntegrityError('Continuation changes an attempted request')
        output.mkdir(parents=True,exist_ok=False)
        self.ledger=LEDGER.with_name('subq-assessment-v1-remaining-allowance') if prior else LEDGER
        durable_mkdir(self.ledger)  # Distinct one-use claim; never resets the original allowance.
        self.output=output
        self.report={'experiment':'subq-assessment-v1','source_commit':self.plan['source_commit'],
                     'plan_sha256':sha((prepared/'plan.json').read_bytes()),'reservations':0,'reserved_guard_usd':0,
                     'calls':[],'snap_reviews':[],'savant_reviews':[],'tactics':[],'dialogue':[],'memory':[],
                     'scope':'Development diagnostics; direct HTTP latency, frozen game clock. No native defaults, private data or hardware evidence.',
                     'pricing':self.plan['pricing'],'limits':self.plan['limits'],'status':'running'}
        if prior_report:
            self.report.update(reservations=prior_report['reservations'],reserved_guard_usd=prior_report['reserved_guard_usd'],
                               calls=copy.deepcopy(prior_report['calls']),prior_report_sha256=PRIOR_SHA,prior_source_commit=prior_report['source_commit'],
                               continuation='Prior responses reused, prior timeout unavailable; only unattempted IDs can call HTTP. Original79-attempt/$20 guard includes both phases.')
        save(self.ledger/'claim.json',{'plan_sha256':self.report['plan_sha256'],'prior_report_sha256':PRIOR_SHA if prior else None},True)
        self.persist()
    def persist(self): save(self.output/'report.json',self.report)
    def call(self,name,body):
        if self.report['status']!='running': raise ValueError('Stopped assessments cannot make another call')
        verify_tools(self.tools)
        previous=getattr(self,'previous',{}).get(name) or next((r for r in self.report['calls'] if r['case']==name),None)
        if previous:
            if previous['body_sha256']!=sha(encoded(body)): raise IntegrityError('Prior request bytes changed')
            return copy.deepcopy(previous.get('response'))  # Includes unavailable; never retries.
        reserve(self.report,body)
        ident=self.report['reservations']
        save(getattr(self,'ledger',LEDGER)/f'{ident}.json',{'case':name,'body_sha256':sha(encoded(body))},True)
        row={'case':name,'request':body,'body_sha256':sha(encoded(body))}
        self.report['calls'].append(row);self.persist()
        endpoint='https://api.subq.ai/v1/'+('chat/completions' if body['model']==SAVANT else 'systemone')
        req=urllib.request.Request(endpoint,data=encoded(body),headers={'Authorization':'Bearer '+self.key,'Content-Type':'application/json'})
        started=time.monotonic()
        try:
            with urllib.request.build_opener(urllib.request.ProxyHandler({}),NoRedirect()).open(req,timeout=45) as response:
                raw=response.read(262145)
        except Exception as error:
            row['failure_type']=type(error).__name__
            if isinstance(error,urllib.error.HTTPError): row['http_status']=error.code
            recoverable=(error.code==429 or error.code>=500) if isinstance(error,urllib.error.HTTPError) else isinstance(error,(OSError,urllib.error.URLError))
            if getattr(self,'continuation',False) and recoverable:
                row['http_seconds']=time.monotonic()-started
                row['unavailable']=True;self.persist();return None
            self.report['status']='stopped_after_uncertain_or_failed_transport';self.persist()
            raise RuntimeError('Stopped; inspect safe report, do not reset allowance') from None
        row['http_seconds']=time.monotonic()-started
        if len(raw)>262144 or self.key.encode() in raw: raise ValueError('Unsafe response')
        result=json.loads(raw)
        if secret_in(result,self.key): raise ValueError('Credential echo')
        encoded(result)  # Reject non-finite JSON before it can poison a durable report.
        if result.get('model')!=body['model']: raise ValueError('Model mismatch')
        usage=result.get('usage')
        names=('prompt_tokens','completion_tokens') if body['model']==SAVANT else ('input_tokens','output_tokens')
        if not isinstance(usage,dict) or any(type(usage.get(k)) is not int or not 0<=usage[k]<=2**32-1 for k in names):
            raise ValueError('Invalid provider usage')
        row.update(response=result,wire_sha256=sha(raw))
        (self.output/f'{ident}.response.json').write_bytes(raw)
        self.persist()
        return result
    def parse(self,mode,job,response):
        if response is None: raise ValueError('Unavailable provider response')
        if mode=='chat':
            choices=response.get('choices')
            if not isinstance(choices,list) or not choices or not isinstance(choices[0],dict):
                raise ValueError('Invalid chat response')
            choice=choices[0]
            if choice.get('finish_reason')!='stop' or not isinstance(choice.get('message'),dict) or choice['message'].get('refusal'):
                raise ValueError('Incomplete/refused chat response')
        path=self.output/'parse-response.json';save(path,response)
        return json.loads(invoke(self.tools,'subq_eval',mode,job,path,'subq'))

def live(prepared,output,key,prior=None):
    state=Live(prepared,output,key,prior);p=state.plan
    try:
        execute(state,prepared,output,p)
    except Exception:
        if state.report['status']=='running': state.report['status']='stopped_after_local_failure'
        state.persist()
        raise RuntimeError('Evaluation stopped; inspect safe report and preserve allowance') from None

def execute(state,prepared,output,p):
    for row in p['reviews']:
        verify_initial(state.tools,row,'atomic')
        response=state.call('snap-'+row['case'],row['body'])
        item={'case':row['case'],'expected_supported':row['expected_supported']}
        try:
            result=state.parse('atomic',row['job'],response)
            item.update(result=result,supported=result['output']['DialogueAssessment']['verdict']=='Supported')
        except (ValueError,subprocess.SubprocessError,KeyError,IndexError): item.update(supported=None,unavailable=True)
        state.report['snap_reviews'].append(item);state.persist()
        if row['savant_body']:
            response=state.call('savant-review-'+row['case'],row['savant_body'])
            item={'case':row['case'],'expected_supported':row['expected_supported']}
            try:
                result=state.parse('chat',row['job'],response)
                item.update(result=result,supported=result['output']['DialogueAssessment']['verdict']=='Supported')
            except (ValueError,subprocess.SubprocessError,KeyError,IndexError): item.update(supported=None,unavailable=True)
            state.report['savant_reviews'].append(item);state.persist()
    for row in p['tactics']:
        verify_initial(state.tools,row,'choice')
        response=state.call('tactic-'+row['case'],row['body'])
        item={'case':row['case']}
        try:
            result=state.parse('choice',row['job'],response)
        except (ValueError,subprocess.SubprocessError,KeyError): item['unavailable']=True
        else:
            directory=Path(row['job']).parent
            save(directory/'history.ai'/f'{result["job_id"]}.result.json',result,True)
            invoke(state.tools,'tactic_choice_eval','apply',prepared/'tactics',row['case'])
            item.update(result=result,accepted=read(directory/'accepted.json'))
        state.report['tactics'].append(item);state.persist()
    response=state.call('tactic-batch',p['tactic_batch'])
    state.report['batch_response']=response
    state.report['batch_choices']={}
    for row in p['tactics']:
        try:
            selected=copy.deepcopy(response)
            selected['answers']={'tactic':response['answers'][row['case']]}
            result=state.parse('choice',row['job'],selected)
            state.report['batch_choices'][row['case']]=result['output']['Tactic']['tactic']
        except (ValueError,KeyError,TypeError,subprocess.SubprocessError):
            state.report['batch_choices'][row['case']]=None
    state.persist()
    for row in p['dialogue']:
        verify_initial(state.tools,row,'chat')
        item={'case':row['case'],'stages':[]};state.report['dialogue'].append(item)
        job_path=Path(row['job']);job=read(job_path)
        for stage in range(4):
            mode='chat' if job['kind']=='Dialogue' else 'atomic'
            body=request(state.tools,job_path,mode)
            response=state.call(f'dialogue-{row["case"]}-{stage}',body)
            try:
                result=state.parse(mode,job_path,response)
                save(job_path.parent/'history.ai'/f'{job["id"]}.result.json',result,True)
            except (ValueError,subprocess.SubprocessError,KeyError,IndexError):
                item['unavailable']=True;state.persist();break
            invoke(state.tools,'dialogue_eval','apply',prepared/'dialogue',row['case'],'reviewed')
            report=read(job_path.parent/'report.json');item['stages'].append({'job':job,'result':result})
            item['accepted']=report;state.persist()
            if report['terminal']: break
            job=report['pending'][0]
            job_path=job_path.parent/'next-job.json';save(job_path,job)
    for row in p['memory']:
        response=state.call('memory-'+row['case'],row['body'])
        item={'case':row['case'],'truth':row['truth']}
        try:
            if response['choices'][0]['finish_reason']!='stop': raise ValueError('Incomplete')
            answer=json.loads(response['choices'][0]['message']['content'])
            if not isinstance(answer,dict) or set(answer)!=set(row['truth'])|{'reply'} or not isinstance(answer['reply'],str) or not 1<=len(answer['reply'])<=240:
                raise ValueError('Invalid memory shape')
            item.update(answer=answer,matches=all(type(answer.get(k)) is type(v) and answer.get(k)==v for k,v in row['truth'].items()))
        except (ValueError,KeyError,IndexError,TypeError): item.update(matches=False,unavailable=True)
        state.report['memory'].append(item);state.persist()
    state.report['status']='completed';state.persist();print(output/'report.json')

def summarize(report):
    summary={}
    for name in ('snap_reviews','savant_reviews'):
        rows=report[name]
        summary[name]={'cases':len(rows),'matches':sum(r.get('supported')==r['expected_supported'] for r in rows if r.get('supported') is not None),
                       'false_accepts':sum(r.get('supported') is True and not r['expected_supported'] for r in rows),
                       'supported_withheld':sum(r.get('supported') is not True and r['expected_supported'] for r in rows),
                       'unavailable':sum(r.get('supported') is None for r in rows)}
    summary['tactics']={'accepted':sum(bool(r.get('accepted',{}).get('replay_matches')) for r in report['tactics']),
                        'batch_valid':sum(v is not None for v in report.get('batch_choices',{}).values()),
                        'teaching_choices':{r['case']:r.get('result',{}).get('output',{}).get('Tactic',{}).get('tactic') for r in report['tactics'][:2]}}
    summary['dialogue']={'approved':sum(bool(r.get('accepted',{}).get('source')) for r in report['dialogue']),
                         'terminal':sum(bool(r.get('accepted',{}).get('terminal')) for r in report['dialogue']),
                         'replay_matches':sum(bool(r.get('accepted',{}).get('replay_matches')) for r in report['dialogue'])}
    summary['memory']={'matches':sum(r.get('matches',False) for r in report['memory']),'cases':len(report['memory'])}
    usage={}
    for model in (SNAP,SAVANT):
        calls=[r for r in report['calls'] if r['request']['model']==model]
        field='usage'
        usage[model]={'calls':len(calls),'successful_http_seconds':[r['http_seconds'] for r in calls if 'response' in r and 'http_seconds' in r],
                      'calls_without_observed_usage':sum('response' not in r for r in calls),
                      'observed_input_tokens':sum(r.get('response',{}).get(field,{}).get('prompt_tokens' if model==SAVANT else 'input_tokens',0) for r in calls),
                      'observed_output_tokens':sum(r.get('response',{}).get(field,{}).get('completion_tokens' if model==SAVANT else 'output_tokens',0) for r in calls)}
    summary['usage']=usage
    return summary

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--live',action='store_true')
    parser.add_argument('--prepared',type=Path)
    parser.add_argument('--continue-from',type=Path,help='Only the pinned8-attempt stopped report; skip all attempted IDs, retaining original cap')
    args=parser.parse_args()
    if not args.live:
        if args.prepared or args.continue_from: parser.error('--prepared/--continue-from are for --live')
        prepare(args.output.resolve());return
    if not args.prepared: parser.error('--live requires --prepared')
    key=os.environ.get('SUBQ_API_KEY','').strip()
    if not key: parser.error('Provide SUBQ_API_KEY only in the host environment')
    live(args.prepared.resolve(),args.output.resolve(),key,args.continue_from.resolve() if args.continue_from else None)
    report=read(args.output.resolve()/'report.json')
    report['summary']=summarize(report);save(args.output.resolve()/'report.json',report)

if __name__=='__main__': main()
