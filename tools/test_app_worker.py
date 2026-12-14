#!/usr/bin/env python3
"""Actual app/child/mock HTTP integration. Never reads real settings or env credentials."""
import argparse
import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile
import threading
import time
from http.server import HTTPServer

import validate_native_session as session

ROOT=Path(__file__).resolve().parent.parent

def exercise(executable, worker=None):
    with tempfile.TemporaryDirectory(prefix='rithmatics-app-worker-') as temporary:
        root=Path(temporary);http=root/'http';http.mkdir()
        fixtures=session.Fixtures(http);fixtures.tactics=2;fixtures.reviews=1
        server=HTTPServer(('127.0.0.1',0),session.handler(fixtures))
        thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        endpoint=f'http://127.0.0.1:{server.server_port}/fixture'
        settings=root/'models.json'
        settings.write_text(json.dumps({'RITHMATICS_LLM_PROFILE':'experimental-subq-v1','RITHMATICS_LLM_URL':endpoint,'RITHMATICS_LLM_MODEL':'subq-savant-1.4','RITHMATICS_LLM_PROVIDER_ID':'mock-app','RITHMATICS_LLM_API_KEY':'private-test-marker','TYPESAFE_ENDPOINT':endpoint,'TYPESAFE_MODEL':'subq-snap-1.3','TYPESAFE_API_KEY':'private-test-marker','TYPESAFE_PROVIDER_ID':'mock-app','RITHMATICS_TACTIC_PROVIDER':'typesafe','RITHMATICS_REVIEW_PROVIDER':'typesafe'}));settings.chmod(0o600)
        def command(manifest):
            if worker:
                return [str(executable),'--headless','--path',str(ROOT/'godot'),'--script',str(ROOT/'tools/probe_app_worker.gd'),'--',str(manifest),str(worker)]
            return [str(executable),'--headless','--xr-mode','off','--',f'--package-worker-probe={manifest}']
        def manifest(mode,path=settings,label=None):
            label=label or mode
            directory=root/label;directory.mkdir()
            if mode=='budget_exhausted':
                spool=directory/'history.ai';spool.mkdir();(spool/'budget.json').write_text(json.dumps({'calls':24,'attempts':{}}))
            value={'version':1,'directory':str(directory),'settings':str(path),'mode':mode}
            output=root/f'{label}.json';output.write_text(json.dumps(value));return output
        try:
            insecure=root/'insecure.json';insecure.write_text(settings.read_text());insecure.chmod(0o644)
            for mode,path,label in [('full',settings,None),('configuration_required',root/'missing.json',None),('configuration_required',insecure,'insecure'),('budget_exhausted',settings,None)]:
                try:
                    result=subprocess.run(command(manifest(mode,path,label)),env=session.clean_env(),text=True,capture_output=True,timeout=45)
                except subprocess.TimeoutExpired as error:
                    captured=(error.stdout or b'')+(error.stderr or b'')
                    raise AssertionError(captured.decode(errors='replace') if isinstance(captured,bytes) else captured) from None
                output=result.stdout+result.stderr
                assert result.returncode==0 and 'SCRIPT ERROR:' not in output and 'ERROR:' not in output,output
                assert ('RITHMATICS_APP_WORKER_OK' if mode=='full' else 'RITHMATICS_APP_WORKER_EXPECTED '+mode) in output,output
                assert 'private-test-marker' not in output
                if mode=='full':
                    pid=int(next(line.split()[-1] for line in output.splitlines() if line.startswith('RITHMATICS_APP_WORKER_STOPPED ')))
                    try:os.kill(pid,0)
                    except ProcessLookupError:pass
                    else:raise AssertionError('Worker survived normal app exit')
            assert len(fixtures.calls)==3,len(fixtures.calls)
            # No queued work or provider warmup on launch; a killed owner leaves no worker.
            proc=subprocess.Popen(command(manifest('orphan')),env=session.clean_env(),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,start_new_session=True)
            try:
                deadline=time.monotonic()+15;pid=None
                # readline is bounded by a separate owner process timeout below.
                import selectors
                selector=selectors.DefaultSelector();selector.register(proc.stdout,selectors.EVENT_READ)
                buffered=b''
                while time.monotonic()<deadline and pid is None:
                    if selector.select(timeout=.25):
                        buffered+=os.read(proc.stdout.fileno(),4096)
                        assert len(buffered)<65536
                        while b'\n' in buffered:
                            line,buffered=buffered.split(b'\n',1)
                            if line.startswith(b'RITHMATICS_APP_WORKER_OWNED '):pid=int(line.split()[-1]);break
                    if proc.poll() is not None:break
                assert pid is not None,'No owned worker marker'
                proc.terminate();proc.wait(timeout=5)
                deadline=time.monotonic()+5
                while time.monotonic()<deadline:
                    try:os.kill(pid,0)
                    except ProcessLookupError:break
                    time.sleep(.05)
                else:raise AssertionError('Worker survived its owning app')
            finally:
                selector.close()
                # Only the isolated test's process group is eligible for cleanup.
                try:os.killpg(proc.pid,signal.SIGKILL)
                except ProcessLookupError:pass
                if proc.poll() is None:proc.wait(timeout=5)
            assert len(fixtures.calls)==3,'Launch/orphan test made an unexpected HTTP call'
        finally:server.shutdown();server.server_close();thread.join(timeout=2)
    print('RITHMATICS_APP_WORKER_INTEGRATION_OK: 3 mock HTTP calls; startup, duplicate, failure, reconnect, quit and orphan checks')

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('executable',type=Path);parser.add_argument('--worker',type=Path)
    args=parser.parse_args();exercise(args.executable.resolve(),args.worker.resolve() if args.worker else None)
