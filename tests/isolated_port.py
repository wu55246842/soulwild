"""Ephemeral playthrough on the engine's dedicated package QA port."""
import json,subprocess
from contextlib import contextmanager
from urllib import request
origin="http://127.0.0.1:4392"

@contextmanager
def engine(exe,folder,env):
    assert env["SOULWILD_TEST_DIR"]==str(folder)
    client=request.build_opener(request.ProxyHandler({}))
    with subprocess.Popen([exe,"--test-world","--fast","--soak","--package-test"],cwd=folder,env=env,
        stdout=subprocess.PIPE,creationflags=subprocess.CREATE_NO_WINDOW) as proc:
        try:
            assert any(line.strip()==("Soulwild "+origin+"/").encode() for line in proc.stdout)
            def call(action=None,**kw):
                assert proc.poll() is None
                body=json.dumps(dict(action=action,**kw)).encode() if action else None
                req=request.Request(origin+("/command" if action else "/state"),body,
                    {"Origin":origin,"Content-Type":"application/json"})
                with client.open(req,timeout=8) as res:data=json.loads(res.read())
                assert data["saved"]
                if not action:assert not data["cloud"]["active"] and data["cloud"]["stats"]["calls"]==0
                return data
            yield call
            call("Quit")
            assert proc.wait(timeout=7)==0
        finally:
            if proc.poll() is None:proc.kill()
