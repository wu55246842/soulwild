"""One local Engine at a time, no WebView or changes to network settings."""
import hashlib
import http.client
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import zipfile

import psutil

import sys
from package_audit import root,version,save_format
ARCHIVE = root/f'dist/Soulwild-{version}-playtest.zip'
LOCAL = '127.0.0.1'


def digest(data):
    return hashlib.sha256(data).hexdigest()


def session(folder, desktop, resume=False):
    port = 4390 if desktop else 4394
    flags = ['--desktop'] if desktop else ['--test-world','--fast','--soak','--stock-test']
    origin = f'http://{LOCAL}:{port}'
    env = {k: os.environ[k] for k in ('SYSTEMROOT', 'WINDIR', 'TEMP', 'TMP') if k in os.environ}
    env.update(LOCALAPPDATA=str(folder / 'profile'), TOKIO_WORKER_THREADS='1', RUST_MIN_STACK='33554432', TEMP=str(folder), TMP=str(folder))
    if not desktop:
        env['SOULWILD_TEST_DIR'] = str(folder / 'test')
    client = http.client.HTTPConnection(LOCAL, port, timeout=4)
    times = []
    counts = {}
    children = set()
    events = set()
    start = time.monotonic()
    with subprocess.Popen([folder/'Engine.exe', *flags], cwd=folder, env=env,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          creationflags=subprocess.CREATE_NO_WINDOW) as engine:
        try:
            assert any(line.strip() == f'Soulwild {origin}/'.encode() for line in engine.stdout)
            proc = psutil.Process(engine.pid)

            def sample():
                assert engine.poll() is None
                rows = proc.net_connections(kind='inet')
                times.append(time.monotonic())
                for child in proc.children():
                    assert child.exe().lower() == str(Path(env['SYSTEMROOT'])/'System32/conhost.exe').lower()
                    assert not child.net_connections(kind='inet')
                    children.add(child.name())
                # A live client connection is a positive control for the per-PID query.
                listening = established = 0
                for row in rows:
                    assert row.type == socket.SOCK_STREAM and row.family == socket.AF_INET
                    assert tuple(row.laddr) == (LOCAL, port)
                    if row.status == psutil.CONN_LISTEN:
                        assert not row.raddr
                        listening += 1
                    else:
                        assert tuple(row.raddr) == client.sock.getsockname()
                        established += int(row.status == psutil.CONN_ESTABLISHED)
                    counts[row.status] = counts.get(row.status, 0) + 1
                assert listening == established == 1

            def call(action=None, **kwargs):
                assert engine.poll() is None
                body = json.dumps(dict(action=action, **kwargs)).encode() if action else None
                client.request('POST' if action else 'GET', '/command' if action else '/state',
                               body, {'Origin': origin, 'Content-Type': 'application/json'})
                response = client.getresponse()
                state = json.loads(response.read())
                assert response.status == 200 and state['saved']
                if not action:
                    cloud = state['cloud']
                    assert state['desktop'] == desktop and not cloud['active']
                    assert cloud['stats']['calls'] == cloud['stats']['usd'] == 0
                    sample()
                    if state['voyage']:
                        events.add(state['voyage']['event'])
                return state

            call()
            if resume:
                call('Load', slot=1, backup=0)
            else:
                call('Begin', slot=1, seed=741, auto=True, difficulty=1, expeditions=True, livelihoods=True, villages=True, society=True, delegate_letters=True)
                call('Speed', value=8)
                while True:
                    state = call()
                    if (state['tick'] >= 64 if desktop else state['voyage']['event'] == 25):
                        break
                    assert time.monotonic() - start < 75
                    time.sleep(.32)
                call('Speed', value=0)
            state = call()
            journey = state['voyage']
            assert state['seed'] == 741 and state['slot'] == 1
            if not desktop:
                assert journey['living']['villages']['society'] and len(journey['history']) == 24 and journey['ending'] in (0, 1, 2)
            call('Quit')
            client.close()
            engine.stdin.close()
            assert engine.wait(timeout=6) == 0
        finally:
            client.close()
            if engine.poll() is None:
                engine.kill()
    return dict(flags=flags, reload=resume, tick=state['tick'], history=len(journey['history']),
                ending=journey['ending'], sampledEvents=sorted(events), port=port,
                seconds=round(time.monotonic()-start, 3), samples=len(times),
                maxGapMs=round(max(b-a for a, b in zip(times, times[1:]))*1000, 1),
                rows=counts, otherObservedEndpoints=0, cloudCalls=0, childProcessesObserved=sorted(children))


def main():
    if not __debug__:
        raise RuntimeError('Run with assertions enabled')
    bundle = digest(ARCHIVE.read_bytes())
    with zipfile.ZipFile(ARCHIVE) as z:
        exe = z.read(ARCHIVE.stem + '/Engine.exe')
    assert exe == (root/'target/release/soulwild.exe').read_bytes()
    with tempfile.TemporaryDirectory(prefix='sw-local-') as tmp:
        base = Path(tmp)
        (base/'test').mkdir()
        (base/'Engine.exe').write_bytes(exe)
        results = [session(base, mode, resume) for mode in (True, False) for resume in (False, True)]
        for a, b in (results[:2], results[2:]):
            assert all(a[k] == b[k] for k in ('tick', 'history', 'ending'))
    evidence=dict(archive=bundle,engine=digest(exe),version=version,saveFormat=save_format,
                  script=digest(Path(__file__).read_bytes()),psutil=psutil.__version__,
                  runs=results,webview=False,physicalDisconnect=False,continuousCapture=False,
                  billingChecked=False,releaseApproved=False)
    if "--record" in sys.argv:
        dst=root/f"knowledge_base/qa/rc{version.replace('.','').lstrip('0')}-offline.json"
        dst.write_bytes((json.dumps(evidence,indent=2)+"\n").encode())
    print("PASS",version,"engine sockets, desktop and society restarts,",sum(r['samples'] for r in results),"samples")
if __name__ == '__main__':main()
