"""Validate scene hashes, reference audio and recovery across actual and simulated write errors."""
from pathlib import Path
import hashlib,json,math,struct,wave
kb=Path(__file__).resolve().parents[1]/"knowledge_base"
def read(name):
    return json.loads((kb/("preview-"+name+".json")).read_text(encoding="utf8"))
def check():
    inv=read("inventory")
    src=inv["sourceFiles"]
    art=read("scenes")
    assert art["ui"]==src["ui/voyage.js"] and art["map"]==src["ui/index.html"]
    assert len(art["frames"])==len(set(art["frames"]))==27
    assert (art["width"],art["height"])==(322,64)
    audio=read("audio")
    assert audio["ui"]==art["ui"] and audio["engine"]==inv["engine"]
    motifs=[v["pitches"] for k,v in audio["runs"].items() if k.startswith(("scene","ending"))]
    assert len(motifs)==len(set(map(tuple,motifs)))==9
    assert len(audio["runs"])==15
    with wave.open(str(kb/"music-sampler.wav"),"rb") as wav:
        assert (wav.getnchannels(),wav.getsampwidth(),wav.getframerate(),wav.getnframes())==(1,2,48000,72*48000)
        clips=set()
        for _ in range(9):
            clip=wav.readframes(8*48000)
            assert any(clip) and clip[:2]==clip[-2:]==b"\0\0"
            clips.add(hashlib.sha256(clip).digest())
        assert len(clips)==9
    sheet=(kb/"scene-sheet.png").read_bytes()
    assert sheet[:8]==b"\x89PNG\r\n\x1a\n" and struct.unpack(">II",sheet[16:24])==(978,612)
    latency=read("latency")
    assert latency["engine"]==inv["engine"] and latency["restored"] and latency["calls"]==0
    assert not latency["webview"] and not latency["framesMeasured"]
    assert [r["speed"] for r in latency["runs"]]==[1,3,8]
    end=0
    for run in latency["runs"]:
        assert run["start"]==end and run["end"]>end and run["pause"]>0
        end=run["end"]
        for metric,n in [("state",100),("load",10)]:
            item=run[metric]
            times=sorted(item["samples"])
            assert len(times)==item["count"]==n and 0<times[0]<=times[-1]<math.inf
            assert [item["median"],item["p95"],item["maximum"]]==[times[n//2-1],times[math.ceil(n*.95)-1],times[-1]]
    disk=read("disk")
    assert disk["base"]==inv["source"] and not disk["hardware"] and disk["failuresPerCase"]==3
    assert set(disk["scripts"])=={"disk.rs","disk.py"}
    for name,signature in disk["scripts"].items():
        assert hashlib.sha256((kb.parent/"tests/policy"/name).read_bytes()).hexdigest()==signature
    assert len(disk["rows"])==12
    assert {(r["slot"],r["phase"]) for r in disk["rows"]}=={(a,b) for a in range(1,4) for b in range(1,5)}
    for r in disk["rows"]:
        assert r["before"]==[80,60,40] and r["retry"]==[95,80,60]
        assert r["failed"]==[[80,60,60],[80,60,40],[80,80,60]][r["slot"]-1]
        assert r["error"]==112 and r["primaryIdentical"] and r["replayRejected"] and r["fee"]==5
    old,new=read("rollback-write")
    assert old["engine"]=="3261be83993237e63fb1169731fcd9b041e02f67d3e9a114ffb8399b0d1888e2"
    assert new["engine"]==inv["engine"]
    assert old["after"]==[3,3,3] and new["after"]==[3,3,2]
    for r in old,new:
        assert r["before"]==[3,2,1] and r["attempts"]==3 and r["beforeGold"]-r["afterGold"]==5
        assert r["primaryIdentical"] and r["replayRejected"] and r["recovered"] and not r["calls"]
    return dict(artFrames=len(art["frames"]),motifs=len(motifs),simulatedWriteFailures=36,backupRestored=True,
                oldRetry=old["after"],newRetry=new["after"],
                desktopReads=300,desktopLoads=30,desktopRestartMatched=True,
                stateP95Ms=[r["state"]["p95"] for r in latency["runs"]])
if __name__=="__main__":print(check())
