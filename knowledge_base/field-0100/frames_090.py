"""Read one normalized display-time export, never capture screens or approve a build."""
import argparse
import csv
from decimal import Decimal, InvalidOperation
from hashlib import sha256
from io import StringIO
import json
from pathlib import Path
import re
import sys

ENGINE = 'c3d973cc97ffa6aa18817bb10c010d4499e54763d554a8a623f677eda2aa1bb8'
COLUMNS = 'device,engine,trace,width,height,speed,scene,frame,present_ms'
SCENES = ('travel', 'storm', 'journal')
KEYS = ('median_ms','p95_ms','p99_ms','worst_ms')


def require(test, message):
    if not test:
        raise ValueError(message)


def number(val):
    require(bool(re.fullmatch(r'[0-9]{1,12}(?:\.[0-9]{1,6})?', val)), 'invalid nonnegative decimal')
    return Decimal(val)


def stats(times):
    values = sorted(times)
    n = len(values)
    median = (values[(n-1)//2] + values[n//2])/2
    data = dict(zip(KEYS, map(float, (median, values[(95*n-1)//100], values[(99*n-1)//100], values[-1]))))
    data.update(intervals=n, duration_ms=float(sum(times)), mean_fps=round(float(1000*n/sum(times)),4),
                over_20_ms=sum(x>20 for x in times), over_33_333_ms=sum(x>Decimal('33.333') for x in times),
                over_50_ms=sum(x>50 for x in times), worst_interval=times.index(values[-1])+1)
    return data


def analyze(raw):
    reader = csv.reader(StringIO(raw.decode('utf-8-sig'), newline=''), strict=True)
    require(next(reader,None)==COLUMNS.split(','), 'wrong header')
    device = trace = None
    stamps = {}
    seq = 0
    last = None
    for i,row in enumerate(reader,2):
        require(len(row)==9, f'wrong field count at {i}')
        dev,engine,label,w,h,speed,scene,frame,ms = row
        if device is None:
            require(dev in ('A','B') and re.fullmatch('[A-Za-z0-9_-]{1,40}',label), 'device or trace ID')
            device,trace = dev,label
        require((dev,engine,label,w,h,speed)==(device,ENGINE,trace,'1920','1080','1'), f'mixed input at {i}')
        require(scene in SCENES, f'unknown scene at {i}')
        if scene!=last:
            require(scene not in stamps, 'each scene must form one contiguous segment')
            stamps[scene] = []
            last = scene
            seq = 0
        seq += 1
        require(frame==str(seq), f'frame missing or duplicated at {i}')
        ts = number(ms)
        require(not stamps[scene] or ts>stamps[scene][-1], f'non-monotone presentation times at {i}')
        stamps[scene].append(ts)
    require(set(stamps)==set(SCENES) and min(map(len,stamps.values()))>=2, 'need all three time series')
    series = {k:[b-a for a,b in zip(v,v[1:])] for k,v in stamps.items()}
    all_times = [x for s in series.values() for x in s]
    return dict(device=device, trace=trace, sha256=sha256(raw).hexdigest(), engine=ENGINE,
                resolution='1920x1080', speed=1, segments={k:stats(v) for k,v in series.items()},
                pooled=stats(all_times), authenticityChecked=False, releaseApproved=False),series


def compare(report, rows):
    reader = csv.DictReader(StringIO(rows.decode('utf-8-sig'), newline=''),strict=True)
    require(reader.fieldnames and len(set(reader.fieldnames))==len(reader.fieldnames),'device columns')
    devices = list(reader)
    require(all(None not in item and None not in item.values() for item in devices),'device rows')
    require(len(devices)==2 and {r['device'] for r in devices}=={'A','B'},'device IDs')
    selected = next(row for row in devices if row['device']==report['device'])
    require(selected['frame_trace']==report['trace'] and selected['resolution']=='1920x1080','trace mismatch')
    require(all(selected[k].strip() for k in ('capture_tool','capture_interval','evidence')), 'missing evidence ID or tool')
    for k in KEYS:
        require(abs(number(selected[k])-Decimal(str(report['pooled'][k])))<=Decimal('0.0005'), 'summary differs for '+k)
    report['summaryMatches'] = True


def svg(report, series):
    lines = ['<svg xmlns="http://www.w3.org/2000/svg" width="1080" height="780" viewBox="0 0 1080 780">',
             '<rect width="1080" height="780" fill="#112530"/>',
             '<g font-family="sans-serif" fill="#f1f6ee">',
             f'<text x="40" y="42" font-size="22">Soulwild 0.10.0-preview.1  /  {report["device"]}  /  {report["trace"]}  /  1080p  1×</text>',
             '<text x="40" y="70">Interval in ms by frame  ·  dashed line 16.67 ms  ·  peak per column</text>']
    ceiling = max(40,report['pooled']['worst_ms'])
    for i,key in enumerate(SCENES):
        top = 130 + 214*i
        data = series[key]
        desc = report['segments'][key]
        lines.append(f'<text x="40" y="{top-12}" font-size="18">{key}   ·   {len(data)} intervals   ·   P95 {desc["p95_ms"]:.3f} ms   ·   max {desc["worst_ms"]:.3f} ms</text>')
        lines.append(f'<rect x="75" y="{top}" width="960" height="155" fill="#213c4b"/>')
        lines.append(f'<text x="12" y="{top+14}">{ceiling:.1f}</text>')
        peaks = {}
        for j,v in enumerate(data):
            x = 75+959*j//max(1,len(data)-1)
            peaks[x] = max(float(v),peaks.get(x,0))
        for x,v in peaks.items():
            color = '#ffc87a' if v>20 else '#75e3ca'
            lines.append(f'<path d="M{x} {top+155} v{-155*v/ceiling:.3f}" stroke="{color}"/>')
        y = top+155-155*1000/60/ceiling
        lines.append(f'<path d="M75 {y:.3f}h960" stroke="#fff" stroke-dasharray="6 4"/>')
    lines.append(f'<text x="40" y="756">CSV SHA-256   {report["sha256"]}</text></g></svg>')
    return '\n'.join(lines)


if __name__=='__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('trace',type=Path)
    parser.add_argument('--devices',type=Path)
    parser.add_argument('--svg',type=Path)
    args = parser.parse_args()
    try:
        report,series = analyze(args.trace.read_bytes())
        if args.devices:
            compare(report,args.devices.read_bytes())
        if args.svg:
            with args.svg.open('x',encoding='utf-8') as f:
                f.write(svg(report,series))
        print(json.dumps(report,indent=2,allow_nan=False))
    except (ValueError,InvalidOperation,KeyError,TypeError,OSError,AttributeError,csv.Error) as exc:
        print('Rejected input or destination:',type(exc).__name__,file=sys.stderr)
        sys.exit(2)
