"""Sequential read-only preview checks on extracted Engine.exe, no launcher."""
import json, os, subprocess, sys, tempfile
from pathlib import Path
from zipfile import ZipFile
from shore_090 import root,sha,test

if not __debug__:
    raise SystemExit('enable assertions')
pharmacy=sys.argv[1:]==['--pharmacy']
care=pharmacy or sys.argv[1:]==['--care']
feelings=care or sys.argv[1:]==['--feelings']
crossing=feelings or sys.argv[1:]==['--crossing']
council=crossing or sys.argv[1:]==['--council']
seasonal=council or sys.argv[1:]==['--climate']
departing=seasonal or sys.argv[1:]==['--departure']
actors=departing or sys.argv[1:]==['--actors']
assert actors or not sys.argv[1:]
version='0.9.0-preview.3' if departing else '0.9.0-preview.2' if actors else '0.9.0-preview.1'
if seasonal:version='0.9.0-preview.4'
if council:version='0.10.0-preview.1'
if crossing:version='0.10.0-preview.2'
if feelings:version='0.10.0-preview.3'
if care:version='0.10.0-preview.4'
if pharmacy:version='0.10.0-preview.5'
bundle=root/'dist'/('Soulwild-'+version+'.zip')
os.chdir(root)
expected='6b1109fa57df024c101f54d31dfe4816146ac7bf7b83581e50c57e388663a713' if actors else '1760fa679016122470d92213fcc6f874c0e64a1b78aeaac9439aa3a6f805422b'
if departing:expected='640a5cd99771e3180f74eebf5bbb65a2c801990a028cf228f78caf176f1361a4'
if seasonal:expected='23cf6739a117a8c6927a84be5eb3c13a0e1fbf1dbd828fdde95dddcd63c932a9'
if council:expected='eb0fc416bea958061b8d6715f6fe739da67f46f2962a01c85d878023cc58bbd4'
if crossing:expected='3c293d2aaad9af69845f3cda3880b4231cfe361ff768453ce034e440c6784eeb'
if feelings:expected='260b892e67d641a777045766a5b0077b9d8f4e5bdef2f5ec62c436cb6a5a9de8'
if care:expected='0134c77fe298c632f6b9d34245adc5f323868e31b454bf35b0f53b197cbb026d'
if pharmacy:expected='c1ab747f4a56dc0654aff43bf84445fb916539fa4e625dd7a2a5b5431681b0b6'
if sha(bundle.read_bytes())!=expected:
    raise SystemExit('wrong archive')
subprocess.run([sys.executable,'-B','desktop/shore_package.py','--verify',*sys.argv[1:]],check=True)
with tempfile.TemporaryDirectory(prefix='sw-090-') as d, ZipFile(bundle) as z:
    temp=Path(d)
    exe=temp/'Engine.exe'
    exe.write_bytes(z.read(bundle.stem+'/Engine.exe'))
    env={k:v for k,v in os.environ.items() if k in ('SYSTEMROOT','WINDIR','PATH','SW_CANVAS')}
    env.update(TOKIO_WORKER_THREADS='1',RUST_MIN_STACK='33554432',UV_THREADPOOL_SIZE='1',
        SOULWILD_JOURNEY_REPORT=str(temp/'journey.json'),TEMP=d,TMP=d)
    if actors:
        from actors_live import live
        report=test(exe,live)
    else:
        report=test(exe)
    assert report['embedded']
    report.update(bundle=sha(bundle.read_bytes()),approval=False,webview=False,desktopEngine=False,tests={})
    extra=['actors.cjs','actors_live.py'] if actors else []
    if feelings:extra.append('internal/feelings.rs')
    if care:extra.extend(['internal/care.rs','care_matrix.py','care.cjs'])
    if pharmacy:extra.extend(['internal/pharmacy.rs','pharmacy_matrix.py','pharmacy.cjs','pharmacy_live.py'])
    if crossing:
        env['SOULWILD_CROSSING_TEST']='1'
        extra.append('internal/crossing.rs')
    if council:
        env['SOULWILD_COUNCIL_TEST']='1'
        extra.extend(['internal/council.rs','internal/balance.rs','climate_balance.py'])
    if seasonal:
        from climate import run
        extra.extend(['climate.cjs','climate.py','internal/climate.rs'])
        report['climate']=run(exe)
        assert report['climate']['engine']==report['engine']
        print('Seasons, 32 weather windows, old save, draft wishes passed',flush=True)
    if departing:
        from departure import departure
        extra.extend(['departure.cjs','departure.py','internal/departure.rs'])
        report['departure']=departure(exe)
        assert report['departure']['engine']==report['engine']
        print('Embarkation, paths and reload passed',flush=True)
    for filename in ['shore_release.py','shore_090.py','shore_090.cjs','dom.cjs','solve_print.cjs','route_tactics.cjs',*extra]:
        report['tests'][filename]=sha((root/'tests'/filename).read_bytes())
    for filename in ['refresh_090.cjs','ui.cjs','desktop-engine.cjs','fair_journey.cjs']:
        path=root/'tests'/filename
        report['tests'][filename]=sha(path.read_bytes())
        out=subprocess.check_output(['node','--v8-pool-size=1',path,exe],env=env,timeout=150)
        if filename=='desktop-engine.cjs':
            assert b'PASS desktop engine' in out
            report['desktopEngine']=True
        print(filename,'passed',flush=True)
    journey=json.loads((temp/'journey.json').read_bytes())
    assert journey['engine']==report['engine'] and journey['mode']=='mock-dom-real-engine'
    assert [(x['lang'],x['events']) for x in journey['runs']]==[('zh',24),('en',24)]
    report['journeys']=journey['runs']
    assert all(x['apiCalls']==0 for x in journey['runs'])
    dst=root/('target/actors' if actors else 'target/shore-art')/'review.json'
    if departing:dst=root/'target/departure/review.json'
    if seasonal:dst=root/'target/climate/review.json'
    if council:
        dst=root/'target/council/review.json'
        dst.parent.mkdir(parents=True,exist_ok=True)
        assert all(len(x['council']['voices'])==3 for x in journey['runs'])
    if crossing:
        dst=root/'target/crossing/review.json'
        dst.parent.mkdir(parents=True,exist_ok=True)
        assert [x['dock']['kept'] for x in journey['runs']]==[True,False]
    if feelings:
        dst=root/'target/feelings/review.json'
        dst.parent.mkdir(parents=True,exist_ok=True)
    if care:
        dst=root/'target/care/review.json'
        dst.parent.mkdir(parents=True,exist_ok=True)
    if pharmacy:
        dst=root/'target/pharmacy/review.json'
        dst.parent.mkdir(parents=True,exist_ok=True)
    dst.write_text(json.dumps(report,indent=2,ensure_ascii=False)+'\n',encoding='utf8')
    print('PASS',[(x['lang'],x['events'],x['ending']) for x in journey['runs']])
