#!/usr/bin/env python3
"""Offline/mock-only SubQ assessment checks. Never loads credentials or calls a provider."""
import contextlib
import copy
import importlib.util
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

spec=importlib.util.spec_from_file_location('subq',Path(__file__).with_name('evaluate_subq.py'))
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)

class SubqTests(unittest.TestCase):
    def test_transport_override_preserves_messages_schema_and_original(self):
        old={'model':'original','temperature':0.3,'max_tokens':128,'messages':[{'role':'user','content':'facts'}],
             'response_format':{'schema':'frozen'}}
        new=m.savant(old)
        self.assertEqual(new['messages'],old['messages']);self.assertEqual(new['response_format'],old['response_format'])
        self.assertEqual((new['temperature'],new['reasoning_effort'],new['max_tokens']),(1,'low',4096))
        self.assertEqual(old['temperature'],0.3)

    def test_reservations_bound_requests_model_bytes_and_conservative_cost(self):
        report={'reservations':0,'reserved_guard_usd':0}
        for _ in range(m.LIMIT): m.reserve(report,{'model':m.SNAP})
        with self.assertRaises(ValueError): m.reserve(report,{'model':m.SNAP})
        for body in [{'model':'latest'},{'model':m.SNAP,'state':'x'*m.MAX_BODY}]:
            with self.assertRaises(ValueError): m.reserve({'reservations':0,'reserved_guard_usd':0},body)
        with self.assertRaises(ValueError):
            m.reserve({'reservations':0,'reserved_guard_usd':20},{'model':m.SAVANT,'max_tokens':4096})

    def test_secret_detection_covers_decoded_keys_and_nested_values(self):
        self.assertTrue(m.secret_in(json.loads('{"\\u0073ecret":"value"}'),'secret'))
        self.assertTrue(m.secret_in({'nested':[{'value':'secret'}]},'secret'))
        self.assertFalse(m.secret_in({'value':'public'},'secret'))

    def test_executable_integrity_is_a_terminal_local_error(self):
        with tempfile.TemporaryDirectory() as root:
            p=Path(root)/'tool';p.write_bytes(b'changed')
            with self.assertRaises(m.IntegrityError): m.verify_tools({'tool':{'path':str(p),'sha256':'0'*64}})
            with self.assertRaises(m.IntegrityError): m.invoke({'tool':{'path':str(p),'sha256':'0'*64}},'tool')

    def test_incomplete_chat_is_not_parsed_or_applied(self):
        state=object.__new__(m.Live)
        for response in [{'choices':None},{'choices':[]},{'choices':[{'finish_reason':'length','message':{}}]},
                         {'choices':[{'finish_reason':'stop','message':{'refusal':'no'}}]}]:
            with self.assertRaises(ValueError): state.parse('chat','unused',response)

    def test_continuation_reuses_both_success_and_timeout_without_reserving_again(self):
        state=object.__new__(m.Live);state.tools={}
        state.report={'status':'running','reservations':8,'calls':[]}
        body={'model':m.SNAP};response={'model':m.SNAP,'answers':{}}
        state.previous={'done':{'body_sha256':m.sha(m.encoded(body)),'response':response},
                        'timeout':{'body_sha256':m.sha(m.encoded(body))}}
        with patch.object(m.urllib.request,'build_opener',side_effect=AssertionError('must not retry')):
            self.assertEqual(state.call('done',body),response)
            self.assertIsNone(state.call('timeout',body))
            self.assertEqual(state.report['reservations'],8)
            with self.assertRaises(m.IntegrityError): state.call('done',{'model':m.SAVANT})

    def test_remaining_phase_counts_unknown_outcome_and_moves_only_to_distinct_work(self):
        with tempfile.TemporaryDirectory() as root:
            root=Path(root);state=object.__new__(m.Live)
            state.output=root;state.key='mock-only-secret';state.tools={};state.continuation=True
            state.ledger=root/'remaining';state.ledger.mkdir()
            state.report={'reservations':8,'reserved_guard_usd':1.5,'calls':[],'status':'running'}
            with patch.object(m.urllib.request,'build_opener') as opener:
                opener.return_value.open.side_effect=TimeoutError()
                self.assertIsNone(state.call('unattempted',{'model':m.SNAP}))
                self.assertEqual(state.report['reservations'],9)
                self.assertTrue((state.ledger/'9.json').exists())
                self.assertEqual(state.report['status'],'running')
                self.assertIsNone(state.call('unattempted',{'model':m.SNAP}))
                self.assertEqual(opener.return_value.open.call_count,1)
                self.assertEqual(state.report['reservations'],9)

    def test_response_file_failure_is_terminal_local_failure_even_in_continuation(self):
        with tempfile.TemporaryDirectory() as root:
            root=Path(root);state=object.__new__(m.Live)
            state.output=root;state.key='mock-only-secret';state.tools={};state.continuation=True;state.plan={}
            state.ledger=root/'remaining';state.ledger.mkdir()
            state.report={'reservations':8,'reserved_guard_usd':1.5,'calls':[],'status':'running'}
            response={'model':m.SNAP,'answers':{},'usage':{'input_tokens':10,'output_tokens':0}}
            class Opener:
                def open(self,*args,**kwargs): return io.BytesIO(json.dumps(response).encode())
            def execute(*args): state.call('unattempted',{'model':m.SNAP})
            with patch.object(m,'Live',return_value=state),patch.object(m,'execute',side_effect=execute),\
                 patch.object(m.urllib.request,'build_opener',return_value=Opener()),\
                 patch.object(Path,'write_bytes',side_effect=OSError('mock local write failure')):
                with self.assertRaises(RuntimeError): m.live(root,root,'mock-only-secret')
            self.assertEqual(state.report['status'],'stopped_after_local_failure')
            self.assertNotIn('unavailable',state.report['calls'][0])
            self.assertEqual(state.report['reservations'],9)

    def test_offline_preparation_and_mock_live_authority_pipeline(self):
        # Exercise private host binaries, accepted fixtures and full replay with synthetic HTTP.
        with tempfile.TemporaryDirectory() as root:
            root=Path(root);prepared=root/'prepared'
            with patch.object(m.urllib.request,'build_opener',side_effect=AssertionError('offline network')):
                with contextlib.redirect_stdout(io.StringIO()): m.prepare(prepared)
            plan=m.read(prepared/'plan.json')
            self.assertEqual([len(plan[k]) for k in ('reviews','tactics','dialogue','memory')],[25,4,9,4])
            self.assertLess(len(m.encoded(plan['tactic_batch'])),32768)
            long=plan['memory'][-1]
            self.assertGreater(len(m.encoded(long['body'])),100000)
            self.assertNotIn('ChalkChanged',json.dumps(long['body']))
            # Mock cleanliness only. This test is deliberately not clean-source/model evidence.
            plan['source_dirty']=False;m.save(prepared/'plan.json',plan)
            (prepared/'plan.sha256').write_text(m.sha((prepared/'plan.json').read_bytes()))
            original_run=m.run
            def clean_run(*args):
                return b'' if args==('git','status','--porcelain') else original_run(*args)
            memory={m.sha(m.encoded(r['body'])):r['truth'] for r in plan['memory']}
            calls=[]
            class Opener:
                def open(self,req,timeout):
                    body=json.loads(req.data);calls.append(body)
                    if body['model']==m.SNAP:
                        answers={}
                        for name,q in body['questions'].items():
                            if q['type']=='noul': answers[name]={'type':'noul','noul':1}
                            else:
                                choices=list(q['criteria'])
                                answers[name]={'type':'choice','choice':choices[0],'confidence':1,
                                               'probabilities':{k:int(k==choices[0]) for k in choices}}
                        response={'model':m.SNAP,'answers':answers,'usage':{'input_tokens':10,'output_tokens':0}}
                    else:
                        props=body['response_format']['json_schema']['schema']['properties']
                        data=json.loads(body['messages'][1]['content'])
                        if 'verdict' in props:
                            answer={'claim':data['proposal']['text'],'assessment':'Synthetic parser contract fixture.','verdict':'Supported'}
                        elif 'lesson' in props:
                            answer={'observation':props['observation']['enum'][0],'lesson':props['lesson']['enum'][0],
                                    'text':'Practice the selected construction carefully.'}
                        else:
                            answer={**memory[m.sha(m.encoded(body))],'reply':'I remember our practice together.'}
                        response={'model':m.SAVANT,'choices':[{'finish_reason':'stop','message':{'content':json.dumps(answer)}}],
                                  'usage':{'prompt_tokens':10,'completion_tokens':20}}
                    return io.BytesIO(json.dumps(response).encode())
            output=root/'live'
            with patch.object(m,'LEDGER',root/'allowance'),patch.object(m,'run',side_effect=clean_run),\
                 patch.object(m.urllib.request,'build_opener',return_value=Opener()):
                with contextlib.redirect_stdout(io.StringIO()): m.live(prepared,output,'mock-only-secret')
                report=m.read(output/'report.json')
                self.assertEqual(report['status'],'completed')
                self.assertEqual(report['reservations'],len(calls))
                self.assertLessEqual(len(calls),m.LIMIT)
                self.assertTrue(all(r['accepted']['replay_matches'] for r in report['tactics']))
                self.assertTrue(all(r['accepted']['terminal'] and r['accepted']['source'] for r in report['dialogue']))
                self.assertTrue(all(r['matches'] for r in report['memory']))
                self.assertEqual(len(report['batch_choices']),4)
                self.assertNotIn('mock-only-secret',(output/'report.json').read_text())
                with self.assertRaises(FileExistsError): m.Live(prepared,root/'repeat','mock-only-secret')
                for group in ('tactics','dialogue'):
                    job=Path(plan[group][0]['job']);original=job.read_bytes()
                    job.write_bytes(original+b' ')
                    fresh=root/('mutated-'+group)
                    with patch.object(m,'LEDGER',fresh):
                        with self.assertRaises(ValueError): m.Live(prepared,root/('bad-'+group),'mock-only-secret')
                        self.assertFalse(fresh.exists())
                    job.write_bytes(original)
                # Refuse a modified plan before making a fresh allowance or HTTP call.
                changed=copy.deepcopy(plan);changed['reviews'][0]['expected_supported']=not changed['reviews'][0]['expected_supported']
                m.save(prepared/'plan.json',changed)
                with self.assertRaises(ValueError): m.Live(prepared,root/'tampered','mock-only-secret')

    def test_authority_failure_stops_instead_of_becoming_provider_unavailability(self):
        # No actual HTTP or files are needed to prove control flow around application.
        class State:
            tools={}
            plan={'reviews':[],'tactics':[{'case':'plain','job':'/tmp/unused/job.json','body':{'model':m.SNAP}}],
                  'dialogue':[],'memory':[],'tactic_batch':{}}
            report={'status':'running','tactics':[]}
            calls=0
            def call(self,*args): self.calls+=1;return {}
            def parse(self,*args): return {'job_id':1}
            def persist(self): pass
        state=State()
        with patch.object(m,'verify_initial'),patch.object(m,'Live',return_value=state),patch.object(m,'save'),\
             patch.object(m,'invoke',side_effect=m.subprocess.CalledProcessError(1,'mock-apply')):
            with self.assertRaises(RuntimeError): m.live(Path('/tmp/unused'),Path('/tmp/unused'),'mock-only-secret')
        self.assertEqual(state.calls,1)
        self.assertEqual(state.report['status'],'stopped_after_local_failure')

    def test_failed_transport_is_reserved_once_and_never_retried(self):
        with tempfile.TemporaryDirectory() as root:
            root=Path(root);state=object.__new__(m.Live);state.tools={}
            state.output=root;state.key='mock-only-secret'
            state.report={'reservations':0,'reserved_guard_usd':0,'calls':[],'status':'running'}
            ledger=root/'ledger';ledger.mkdir()
            with patch.object(m,'LEDGER',ledger),patch.object(m.urllib.request,'build_opener') as opener:
                opener.return_value.open.side_effect=TimeoutError()
                with self.assertRaises(RuntimeError): state.call('timeout',{'model':m.SNAP})
                self.assertEqual(opener.return_value.open.call_count,1)
                self.assertEqual(state.report['reservations'],1)
                self.assertEqual(state.report['status'],'stopped_after_uncertain_or_failed_transport')
                self.assertTrue((ledger/'1.json').exists())
                with self.assertRaises(ValueError): state.call('repeat',{'model':m.SNAP})
                self.assertEqual(opener.return_value.open.call_count,1)

if __name__=='__main__': unittest.main()
