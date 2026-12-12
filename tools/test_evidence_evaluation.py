#!/usr/bin/env python3
"""Offline/mock-only bounded evaluation checks; never reads credentials."""
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import evaluate_dialogue_evidence as m

class Tests(unittest.TestCase):
    def test_offline_and_full_mock_authority_pipeline(self):
        with tempfile.TemporaryDirectory() as root:
            root=Path(root);prepared=root/'prepared'
            with patch.object(m.base.urllib.request,'build_opener',side_effect=AssertionError('offline')):
                with contextlib.redirect_stdout(io.StringIO()):m.prepare(prepared)
            plan=m.base.read(prepared/'plan.json')
            self.assertEqual(len(plan['generations']),9)
            self.assertEqual(len(plan['data']['cases']),24)
            self.assertEqual(m.base.LIMIT,79) # historical allowance unchanged
            plan['source_dirty']=False;m.base.save(prepared/'plan.json',plan)
            (prepared/'plan.sha256').write_text(m.base.sha((prepared/'plan.json').read_bytes()))
            real_run=m.base.run
            def run(*args):
                return b'' if args==('git','status','--porcelain') else real_run(*args)
            memory={m.base.sha(m.base.encoded(row['request'])):row['truth'] for row in plan['data']['memory']}
            calls=[]
            class Opener:
                def open(self,request,timeout):
                    body=json.loads(request.data);calls.append(body)
                    if body['model']==m.base.SNAP:
                        response={'model':m.base.SNAP,'usage':{'input_tokens':1,'output_tokens':0},'answers':{k:{'type':'noul','noul':1} for k in ['facts','rules','roles','lesson']}}
                    else:
                        digest=m.base.sha(m.base.encoded(body))
                        if digest in memory:answer={**memory[digest],'reply':'You keep your learned technique.'}
                        else:
                            context=json.loads(body['messages'][1]['content']);lesson=context['lessons'][0]
                            answer={'observation':context['facts'][0],'lesson':lesson['id'],'text':lesson['guidance']}
                        response={'model':m.base.SAVANT,'usage':{'prompt_tokens':1,'completion_tokens':1},'choices':[{'finish_reason':'stop','message':{'content':json.dumps(answer)}}]}
                    if len(calls)==26:response['answers']['facts']['noul']=0 # First fresh review rejects; no revision call allowed.
                    return io.BytesIO(json.dumps(response).encode())
            with patch.object(m,'LEDGER',root/'allowance'),patch.object(m.base,'run',side_effect=run),patch.object(m.base.urllib.request,'build_opener',return_value=Opener()):
                with contextlib.redirect_stdout(io.StringIO()):m.live(prepared,root/'live','mock-secret-only')
                with self.assertRaises(FileExistsError):m.live(prepared,root/'repeat','mock-secret-only')
            report=m.base.read(root/'live/report.json');self.assertEqual(report['status'],'completed')
            self.assertEqual(report['reservations'],46);self.assertEqual(len(calls),46)
            self.assertEqual(len(list((root/'allowance').glob('*.json'))),47)
            self.assertEqual(len(report['dialogue']),9)
            for index,row in enumerate(report['dialogue']):
                self.assertEqual(len(row['stages']),2)
                if index==0:
                    self.assertIsNone(row['accepted']['source'])
                    self.assertEqual(len(row['accepted']['pending']),1)
                    self.assertEqual(row['accepted']['pending'][0]['prompt_version'],'sera-v13')
                else:self.assertIsNotNone(row['accepted']['source'])
                for key in ['replay_matches','checkpoint_reopen_matches','duplicate_receipt_matches']:self.assertTrue(row['accepted'][key])
            self.assertTrue(all(row['matches'] for row in report['memory']))
            # Mock approvals demonstrate transport only; the false labels are intentionally not matched.
            self.assertEqual(sum(row['supported']!=row['expected_supported'] for row in report['authored_reviews']),12)

    def test_tamper_and_attempt_scope(self):
        with tempfile.TemporaryDirectory() as root:
            state=object.__new__(m.Live);state.tools={};state.output=Path(root);state.ledger=Path(root)/'ledger';state.ledger.mkdir()
            state.key='mock-secret-only';state.continuation=True;state.previous={};state.allowed={'one'}
            state.report={'status':'running','reservations':0,'reserved_guard_usd':0,'calls':[]}
            with patch.object(m.base.urllib.request,'build_opener') as opener:
                opener.return_value.open.side_effect=TimeoutError()
                self.assertIsNone(state.call('one',{'model':m.base.SNAP}))
                with self.assertRaises(m.base.IntegrityError):state.call('one',{'model':m.base.SNAP})
                with self.assertRaises(m.base.IntegrityError):state.call('other',{'model':m.base.SNAP})
                self.assertEqual(opener.return_value.open.call_count,1)
                state.report['reservations']=46;state.allowed.add('last')
                with self.assertRaises(m.base.IntegrityError):state.call('last',{'model':m.base.SNAP})

if __name__=='__main__':unittest.main()
