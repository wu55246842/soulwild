"""Read-only voyage event guide against a real trading post and a legacy-style voyage."""
import os,sys,tempfile,subprocess
from forge_live import root,engine,key,wait
if not __debug__:raise RuntimeError("Enable assertions")
exe=root/"target"/("debug" if "--debug" in sys.argv else "release")/"soulwild.exe"
def chart(s):return s["voyage"]["frontier"]
def issue(call,kind,**kw):
    s=call()
    call("Outer",**key(s),revision=chart(s)["revision"],order=dict(kind=kind,**kw))
def browser(call,mode):
    before=call()
    subprocess.run(["node","tests/events_browser.cjs",mode],cwd=root,check=True,timeout=95)
    s=call()
    assert s["voyage"]==before["voyage"] and s["tick"]==before["tick"] and not s["cloud"]["stats"]["calls"]
with tempfile.TemporaryDirectory(prefix="sw-events-") as tmp:
    env={k:v for k,v in os.environ.items() if k in ("SYSTEMROOT","WINDIR","PATH")}
    env.update(TEMP=tmp,TMP=tmp,SOULWILD_TEST_DIR=tmp,LOCALAPPDATA=tmp,TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432")
    with engine(exe,tmp,env) as call:
        call("Begin",slot=1,seed=741,difficulty=1,roles=[0,1,2],auto=True,expeditions=True,
             delegate_letters=True,livelihoods=True,villages=True,society=True)
        call("Speed",value=0)
        issue(call,"sail",island=0)
        call("Speed",value=1)
        wait(call,lambda s:chart(s)["trip"]["phase"]=="ashore")
        call("Speed",value=0)
        for cell in (28,13,34):
            issue(call,"walk",cell=cell)
            issue(call,"investigate",choice=0)
        issue(call,"return")
        call("Speed",value=1)
        wait(call,lambda s:not chart(s)["trip"])
        call("Speed",value=0)
        issue(call,"found",island=0,tick=call()["tick"])
        issue(call,"manage_post",island=0,tick=call()["tick"],mode=3)
        call("Speed",value=8)
        wait(call,lambda s:chart(s)["posts"][0]["days"]>=4)
        call("Speed",value=0)
        post=chart(call())["posts"][0]
        assert post["days"]==4 and post["petitions"]["current"]
        print("Post",post["petitions"]["current"],flush=True)
        browser(call,"full")
        call("Begin",slot=2,seed=19,difficulty=1,roles=[0,1,2],auto=False,expeditions=True,delegate_letters=True)
        call("Speed",value=0)
        browser(call,"light")
        print("PASS independent clocks, real post, read-only, light voyage")
