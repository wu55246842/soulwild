"""Build a separate blank kit from the pinned blank 0.8.9 kit. No observation carryover."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZIP_DEFLATED
import tempfile,sys,subprocess,json,shutil
if not __debug__:raise SystemExit("Assertions required")
root=Path(__file__).resolve().parents[1]
dist=root/'dist'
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
stem='Soulwild-'+version
game=dist/(stem+'.zip')
out=dist/(stem+'-field-kit.zip')
kit=root/('knowledge_base/field-090-2' if actors else 'knowledge_base/field-090')
if departing:kit=root/'knowledge_base/field-090-3'
if seasonal:kit=root/'knowledge_base/field-090-4'
if council:kit=root/'knowledge_base/field-0100'
if crossing:kit=root/'knowledge_base/field-0100-2'
if feelings:kit=root/'knowledge_base/field-0100-3'
if care:kit=root/'knowledge_base/field-0100-4'
if pharmacy:kit=root/'knowledge_base/field-0100-5'
old=dist/'Soulwild-0.8.9-preview-field-kit.zip'
digest=lambda b:sha256(b).hexdigest()
assert digest(old.read_bytes())=='3ea6632dcf1af0ba9a9d931bb57ae3b7c0e03f7500b295442b03b7f312d155fd'
bundle=digest(game.read_bytes())
assert bundle==('c1ab747f4a56dc0654aff43bf84445fb916539fa4e625dd7a2a5b5431681b0b6' if pharmacy else '0134c77fe298c632f6b9d34245adc5f323868e31b454bf35b0f53b197cbb026d' if care else '260b892e67d641a777045766a5b0077b9d8f4e5bdef2f5ec62c436cb6a5a9de8' if feelings else '3c293d2aaad9af69845f3cda3880b4231cfe361ff768453ce034e440c6784eeb' if crossing else 'eb0fc416bea958061b8d6715f6fe739da67f46f2962a01c85d878023cc58bbd4' if council else '23cf6739a117a8c6927a84be5eb3c13a0e1fbf1dbd828fdde95dddcd63c932a9' if seasonal else '640a5cd99771e3180f74eebf5bbb65a2c801990a028cf228f78caf176f1361a4' if departing else '6b1109fa57df024c101f54d31dfe4816146ac7bf7b83581e50c57e388663a713' if actors else '1760fa679016122470d92213fcc6f874c0e64a1b78aeaac9439aa3a6f805422b')
with ZipFile(game) as z:
    engine=digest(z.read(stem+'/Engine.exe'))
def revise(s):
    return (s.replace('0.8.9-preview',version).replace('0.8.9',version)
        .replace('d7910decb297c7bc069a31c41b9e63b0c3ea41a8fe01754c0d66fae5b6a88995',engine)
        .replace('d7910dec',engine[:8]).replace('c048e71e6be4d794aeea5aca60a2615049465b2e903378af8ad338c75ebf2bbd',bundle)
        .replace('港务现场表','药船现场表' if pharmacy else '会诊现场表' if care else '心绪现场表' if feelings else '码头现场表' if crossing else '议事现场表' if council else '四季现场表' if seasonal else '启航现场表' if departing else '旅人手记现场表' if actors else '群岛地图现场表')
        .replace(version+' PREVIEW　·　D7910DEC',version+'　·　'+engine[:8].upper()))
with ZipFile(old) as z:
    data={name:revise(z.read(name).decode()).encode() for name in z.namelist()}
assert (version+'　·　'+engine[:8].upper()).encode() in data['playtest.html']
assert all(b'd7910dec' not in v.lower() and b'0.8.9' not in v for v in data.values())
data['START.md']+="""
## 地图专项

使用独立空槽。每轮独立试玩结束后才提示快捷键。按 M 切到全景，点旅人返回近景，再试多人同地时逐一点选、拖动和取消。map_pick 记录实际表现。map_ports 核对 P、左右键、Esc、五港地名和集市是否一致，同时确认打开面板没有交易。map_trail 检查 T 的历史实线和计划虚线，切换人物、低动态和重新载入后核对路径，记录能否解释一次改道。失败保留截图或视频编号。

同版核验帧时间可运行 python -B frames_090.py A.csv --devices devices.csv。输入列为 device,engine,trace,width,height,speed,scene,frame,present_ms。每行记录同一设备 A 或 B 的同一引擎摘要与曲线编号，1920、1080、1 倍速，三个连续分段 travel、storm、journal 各自从 1 编号，时间为显示帧的递增累计毫秒。按原始显示数据导出，不可删去异常帧。统计程序不采集屏幕或录音。

""".encode()
data['frames_090.py']=revise((root/'knowledge_base/qa/frames_089.py').read_text(encoding='utf8')).encode()
lines=data['display.csv'].decode().splitlines()
checks=['map_pick','map_ports','map_trail']
if actors:
    checks.extend(['look','action_receipts','animation'])
    data['START.md']+="""
## 旅人专项

自由试玩结束后再做以下检查。look 记录修改外观后切人、换槽和恢复默认的结果。action_receipts 检查三人的行动回看，挑一条与背包变化对照，点击定位后按 F 返回，保存并读档，确认记录清空。animation 检查近景与侧栏中的工具、姿态和装备，在暂停与低动态下确认状态仍然可读。没有遇到的动作留空，补记时间、旅人、显示设置和画面编号。
""".encode()
if departing:
    checks.extend(['crew_setup','first_stop','compare_restore'])
    data['START.md']+="""
## 启航专项

独立试玩后测试。crew_setup 记录三人名字、手写性格、出身和外观在切换、取消、登船与读档时的表现。first_stop 检查首站与行动回看，记录两人同去一处时的提示及改道原因。compare_restore 用种子 741、第一人、赚钱心愿，记下勇敢路线后改成谨慎，检查新旧路线、距离、选择恢复后的人物和外观。更换种子时旧对照应清除。没有实测的项目留空。
""".encode()
if seasonal:
    checks.extend(['calendar','harvest','season_reload'])
    data['START.md']+="""
## 季节专项

独立试玩结束后按 C 或点天气。calendar 记录时段、天气、季节与低动态模式下的辨识度，跨季时检查镜头是否跳转。harvest 选人拟定采集心愿，分别试取消、保存和禁止钓鱼，比较实际一次收获与结算时的季节。season_reload 使用独立测试档，在换季前后记录步数、背包和港口库存，读档检查是否重复结算。保留证据编号。未实测的项目留空。
""".encode()
if council:
    # Keep the display matrix at twelve rows. Record the three council
    # checks together in one supplementary field on every device.
    checks.append('council')
    data['START.md']+="""
## 议事专项

完整旅程主动模式第 24 幕展开三人意见，核对姓名、理由、时间与调查、援助、承诺记录。试选与建议不同的可用结局，退出重读后查看议事回顾。三项均符合时填 PASS，任一失败填 FAIL 并保留证据，未完成请留空。
""".encode()
if crossing:
    checks.extend(['dock_word','dock_routes','dock_response'])
    data['START.md']+="""
## 码头之约

主动模式第 6 幕依次试考虑、取消、确认。dock_word 记录是否理解不承诺的走法与确认后不能撤回的限制。dock_routes 在第 7 幕分别试点两人的建议与四种预演，检查物资、实际下令、承诺期限与到达结果。dock_response 记录第 8 幕信任、救援条件、人物回顾与终章双方说法。保留证据编号，未经历的项目请留空。
""".encode()
if feelings:
    checks.extend(['mood','rest','diversion'])
    data['START.md']+="""
## 心绪与短休

mood 记录是否看懂压力、安全感和个人阈值，切换旅人时检查最近原因。rest 在陆地短休，暂停、重开并恢复，观察剩余步数、冷却和任务期限。diversion 记录紧张时回村的前置条件和下一次目的地。保留旅人、步数、语言与证据编号，未经历的项目请留空。
""".encode()
if care:
    checks.extend(['consult','override','care_memory'])
    data['START.md']+="""
## 岛间会诊

完整旅程中由医师接应或让同伴救助医师。consult 记录能否复述建议及库存、体力和候诊的影响。override 记录主动改选、物资扣除和恢复结果。care_memory 记录回顾及终章理由能否对应当事人的经历。注明事件编号、语言、证据编号，未经历项留空。
""".encode()
if pharmacy:
    checks.extend(['herb_book','herb_route','herb_arrival'])
    data['START.md']+="""
## 五港药船

使用空槽开始完整旅程，升级前备份存档。herb_book 检查集市早班记录、调拨数量与最新库存。herb_route 记录是否能在地图分辨药船和粮船，在途重启后确认航线与货物。herb_arrival 核对村民照护、入库、次日价格及医师意见。记录步数、语言及证据编号，未经历的情形留空。
""".encode()
lines[0]=lines[0].replace('three_chapters',','.join(checks)+',three_chapters')
data['display.csv']=('\r\n'.join([lines[0]]+[v+','*len(checks) for v in lines[1:]])+'\r\n').encode()
with tempfile.TemporaryDirectory(prefix='sw-field090-') as tmp:
    base=Path(tmp)
    for n,v in data.items():(base/n).write_bytes(v)
    def evaluate():
        return json.loads(subprocess.check_output([sys.executable,'-B','-I','review.py'],cwd=base))
    empty=evaluate()
    assert empty['engine']==engine and empty['version']==version and len(empty['missing'])==24
    assert not empty['observations']['observed'] and not empty['releaseApproved']
    export=revise((root/'tests/port_export.cjs').read_text()).replace(r'0\.8\.9',version.replace('.',r'\.'))
    (base/'export.cjs').write_text(export,encoding='utf8')
    result=subprocess.check_output(['node','export.cjs'],cwd=base)
    (base/'playtest-template.csv').write_bytes(result)
    assert evaluate()['observations']['thresholdsReached']
    import csv
    display=base/'display.csv'
    with display.open(encoding='utf8',newline='') as f:rows=list(csv.DictReader(f))
    for offset in range(0,len(checks),len(rows)):
        batch=checks[offset:offset+len(rows)]
        for row,k in zip(rows,batch):row[k]='FAIL'
        with display.open('w',newline='') as f:
            w=csv.DictWriter(f,list(rows[0]));w.writeheader();w.writerows(rows)
        assert evaluate()['failed']==[f'V{i+1:02}' for i in range(len(batch))]
        for row,k in zip(rows,batch):row[k]=''
    staged=base/out.name
    with ZipFile(staged,'x',ZIP_DEFLATED) as z:
        for n,v in sorted(data.items()):z.writestr(n,v)
    if not out.exists():
        with out.open('xb') as f:f.write(staged.read_bytes())
    with ZipFile(out) as z:
        assert z.namelist()==sorted(data) and all(z.read(k)==v for k,v in data.items())
    if not kit.exists():
        kit.mkdir()
        for n,v in data.items():(kit/n).write_bytes(v)
    assert all((kit/n).read_bytes()==v for n,v in data.items())
    print(f'PASS empty kit, simulated export and {len(checks)} failures. Actual participants = 0.',digest(out.read_bytes()))
