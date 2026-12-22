"""Opt-in release matrix on Windows. Does not contact a cloud model."""
from pathlib import Path
import os,subprocess,sys
from matrix_report import root,report

def main():
    if not __debug__:raise RuntimeError("Enable assertions")
    env={k:v for k,v in os.environ.items() if not any(x in k.upper() for x in ("TOKEN","SECRET","KEY","PASSWORD","SOULWILD","STEAM"))}
    env.update(TOKIO_WORKER_THREADS="1",RUST_MIN_STACK="33554432",CARGO_BUILD_JOBS="1",
               RUST_TEST_THREADS="1",PYTHONUTF8="1")
    target=root/"target"
    target.mkdir(exist_ok=True)
    cmd=["cargo","test","--release","--offline","--locked","-j","1"]
    for mode,test,name in [("long",[],"rc12-release"),("endurance",["policy_matrix"],"endure12"),
                           ("generations",["policy_matrix"],"era1800"),("distance",["policy_matrix"],"distance12")]:
        env["SW_MATRIX"]=mode
        with (target/(name+".log")).open("wb") as stream:
            subprocess.run([*cmd,*test,"--","--test-threads=1","--nocapture"],env=env,cwd=root,
                stdout=stream,stderr=subprocess.STDOUT,check=True)
    subprocess.run(["cargo","build","--release","--offline","--locked","-j","1"],env=env,cwd=root,check=True)
    subprocess.run([sys.executable,"-B","tests/performance_live.py"],env=env,cwd=root,check=True)
    report()
if __name__=="__main__":main()
