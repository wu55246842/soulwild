"""Check session receipts from the real engine before and after a reload."""
import json,subprocess,time
from shore_090 import root,sha

def compare(call,command,state):
    # Same world, slot position, party, campaign and wish. Only the trait changes.
    result=[]
    for slot,trait,kind in [(1,'谨慎','fish'),(3,'勇敢','wolf')]:
        if slot==1:command('Load',slot=1,backup=0)
        else:command('Begin',slot=3,seed=741,auto=False,difficulty=1,expeditions=True)
        start=state()
        a=start['agents'][0]
        assert start['tick']==0 and start['speed']==0 and not any(start['activities'])
        base=[start['seed'],start['sites'],start['agents']]
        if slot==1:reference=base
        else:assert reference==base
        args=dict(index=0,generation=start['generation'],revision=a['revision'],
                  persona=dict(name=a['persona']['name'],soul=trait,prompt='赚钱'))
        prediction=json.loads(call('/command',action='PreviewWish',**args))
        assert prediction['first']['kind']==kind and prediction['mind']['aim']=='赚钱'
        assert state()['agents']==start['agents']
        command('Edit',**args)
        assert state()['agents'][1:]==start['agents'][1:]
        command('Auto',instance=start['voyage']['id'],value=True)
        for _ in range(120):
            current=state()
            rows=current['activities'][0]
            if rows:break
            time.sleep(.02)
        command('Speed',value=0)
        assert rows and rows[-1]['kind']==kind,rows
        receipt=rows[-1]
        assert current['sites'][receipt['site']]['id']==prediction['first']['site']
        assert current['agents'][0]['bag']['gold']-a['bag']['gold']==receipt['change'][0]
        assert current['agents'][0]['hp']-a['hp']==receipt['change'][7]
        if kind=='fish':assert receipt['change'][1]==3
        else:assert receipt['change'][7]<0
        result.append(dict(trait=trait,aim='赚钱',start=a['pos'],reason=prediction['reason'],
            projected=prediction['first'],actual=receipt))
    return result

def live(call,tmp,env):
    def command(action,**params):
        assert json.loads(call('/command',action=action,**params))['saved']
    def state():
        data=json.loads(call('/state'))
        assert not data['cloud']['active'] and not data['cloud']['stats']['calls']
        return data
    command('Speed',value=8)
    observed=set()
    for _ in range(90):
        current=state()
        for group in current['activities']:
            assert len(group)<=5
            for r in group:
                observed.add(r['kind'])
                assert len(r['change'])==9 and 0<r['tick']<=current['tick']
                if r['site'] is not None:
                    site=current['sites'][r['site']]
                    assert site['pos']==r['pos']
                    assert site['kind']==r['kind'] or r['kind']=='shortage'
                if r['kind']=='meal':assert (r['change'][1],r['change'][8])==(-1,52)
        if current['tick']>=480 or not current['speed']: break
        time.sleep(.025)
    command('Speed',value=0)
    now=state()
    assert now['slot']==2 and len(now['onDuty'])==3
    assert list(map(len,now['activities']))==[5,5,5],now['tick']
    for rows in now['activities']:
        assert all(x['tick']>=y['tick'] for x,y in zip(rows,rows[1:]))
    assert b'"activities"' not in (tmp/'check.slot2.json').read_bytes()
    command('Load',slot=2,backup=0)
    restored=state()
    assert restored['generation']>now['generation'] and restored['activities']==[[],[],[]]
    assert restored['tick']==now['tick']
    for a,b in zip(restored['agents'],now['agents']):
        for field in ('pos','bag','hp','energy'):assert a[field]==b[field]
    snapshot=tmp/'sample.json'
    snapshot.write_text(json.dumps(dict(now,width=json.loads(call('/map'))['w'])),encoding='utf8')
    dest=root/'target/actors'
    subprocess.run(['node','--v8-pool-size=1','tests/actors.cjs',dest,snapshot],cwd=root,env=env,timeout=30,check=True)
    return dict(seed=now['seed'],tick=now['tick'],observed=sorted(observed),records=now['activities'],
        paired=compare(call,command,state),
        localizedClicks=30,clearedOnLoad=True,apiCalls=0,fixtureSheet=sha((dest/'actors.png').read_bytes()))
