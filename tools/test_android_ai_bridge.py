#!/usr/bin/env python3
"""Scoped device-spool transport with a fake app sandbox and real Rust authority."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
import bridge_android_ai as bridge

ROOT = Path(__file__).resolve().parent.parent


class Device:
    def __init__(self, path): self.path = path
    def read(self, name, limit):
        data = (self.path/name).read_bytes()
        if len(data) > limit: raise ValueError('oversized')
        return data
    def requests(self): return [p.name for p in self.path.glob('*.request.json')]
    def publish(self, name, data):
        pending = self.path/(name+'.pending')
        pending.write_bytes(data)
        pending.replace(self.path/name)


def metadata(stream):
    return json.dumps({'transport_version':1,'stream_id':stream,'domain_schema':2,'ruleset':'demo-adaptation-v2'},separators=(',',':')).encode()


class Tests(unittest.TestCase):
    def test_reconnect_cancellation_stream_change_and_immutable_conflict(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            app, host = root/'app', root/'host'
            app.mkdir()
            device = Device(app)
            (app/'transport.json').write_bytes(metadata('a'*64))
            raw = b'{"id":1,"fixture":"immutable"}'
            (app/'1.request.json').write_bytes(raw)
            first = bridge.sync(device, host)
            scope = Path(first['host_spool'])
            (scope/'budget.json').write_bytes(b'{"calls":1}')
            (scope/'1.failure.json').write_bytes(b'{"error":"private-host-error-do-not-copy"}')
            bridge.sync(device, host)
            delivery = (app/('a'*64+'.1.bridge.json')).read_bytes()
            self.assertNotIn(b'private-host-error', delivery)
            self.assertEqual(json.loads(delivery)['outcome'], 'Unavailable')
            (app/'1.request.json').unlink()
            bridge.sync(device, host)
            self.assertTrue((scope/'1.cancelled.json').exists())
            self.assertEqual((scope/'1.request.json').read_bytes(), raw)
            (app/'1.request.json').write_bytes(raw)
            bridge.sync(device, host)
            self.assertFalse((scope/'1.cancelled.json').exists())
            self.assertEqual((scope/'budget.json').read_bytes(), b'{"calls":1}')
            (app/'1.request.json').write_bytes(b'{"id":1,"fixture":"different"}')
            with self.assertRaises(ValueError): bridge.sync(device, host)
            (app/'transport.json').write_bytes(metadata('b'*64))
            second = bridge.sync(device, host)
            self.assertNotEqual(first['host_spool'], second['host_spool'])
            self.assertTrue((scope/'1.cancelled.json').exists())
            self.assertEqual((scope/'1.request.json').read_bytes(), raw)

    def test_invalid_names_sizes_ids_and_identity_change_do_not_publish_host_jobs(self):
        for failure in ['name','size','id','identity']:
            with tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                app = root/'app'
                app.mkdir()
                (app/'transport.json').write_bytes(metadata('a'*64))
                device = Device(app)
                (app/'1.request.json').write_bytes(b'{"id":1}')
                if failure == 'name': device.requests = lambda: ['../1.request.json']
                if failure == 'size': (app/'1.request.json').write_bytes(b' '*32769)
                if failure == 'id': (app/'1.request.json').write_bytes(b'{"id":true}')
                if failure == 'identity':
                    read = device.read
                    count = [0]
                    def changing(name, limit):
                        if name == 'transport.json':
                            count[0] += 1
                            return metadata(('a' if count[0] == 1 else 'b')*64)
                        return read(name,limit)
                    device.read = changing
                with self.assertRaises((ValueError, RuntimeError)):
                    bridge.sync(device, root/'host')
                self.assertFalse((root/'host').exists())

    def test_recorded_worker_result_reaches_authority_once_and_replays(self):
        host = next(line.split(': ',1)[1] for line in subprocess.check_output(['rustc','-vV'],text=True).splitlines() if line.startswith('host: '))
        subprocess.run(['cargo','build','--offline','--locked','--target-dir',str(ROOT/'target'),'--target',host,'-p','state_local','--example','bridge_fixture'],cwd=ROOT,check=True,capture_output=True)
        driver = ROOT/'target'/host/'debug/examples/bridge_fixture'
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run([str(driver),'prepare',str(root)],check=True,capture_output=True)
            # Exercise real command quoting/stdin/atomic rename through a local ADB shim.
            adb = root/'fake-adb'
            adb.write_text("""#!/usr/bin/env python3
import shlex, subprocess, sys
from pathlib import Path
if sys.argv[1:4] != ['-s','fixture-serial','exec-out']: sys.exit(2)
args=shlex.split(sys.argv[4])
if args[:4] != ['run-as','org.rithmatics.androidxrlab','sh','-c']: sys.exit(3)
result=subprocess.run(args[2:],cwd=Path(__file__).parent/'app',input=sys.stdin.buffer.read())
sys.exit(result.returncode)
""")
            adb.chmod(0o755)
            device = bridge.Adb(str(adb), 'fixture-serial', bridge.PACKAGES[0])
            first = bridge.sync(device, root/'host')
            scope = Path(first['host_spool'])
            requests = list(scope.glob('*.request.json'))
            self.assertEqual(len(requests),1)
            number = json.loads(requests[0].read_bytes())['id']
            raw = (root/'recorded-result.json').read_bytes()
            (scope/f'{number}.result.json').write_bytes(raw)
            self.assertEqual(bridge.sync(device,root/'host')['delivered'],1)
            wire = root/'app/files/demo-history-v2.ai'/f"{first['stream_id']}.{number}.bridge.json"
            before = wire.stat().st_mtime_ns
            self.assertEqual(bridge.sync(device,root/'host')['delivered'],1)
            self.assertEqual(wire.stat().st_mtime_ns, before)
            accepted = subprocess.run([str(driver),'accept',str(root)],check=True,capture_output=True,text=True)
            self.assertIn('RITHMATICS_BRIDGE_FIXTURE_OK',accepted.stdout)
            last = bridge.sync(device,root/'host')
            self.assertEqual(last['active'],0)
            self.assertTrue((scope/f'{number}.cancelled.json').exists())
            subprocess.run([str(driver),'accept',str(root)],check=True,capture_output=True)


if __name__ == '__main__': unittest.main()
