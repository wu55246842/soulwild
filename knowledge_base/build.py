"""Build the offline handbook from its curated Markdown sources."""
import argparse
import html
import json
from pathlib import Path
import re
import sys

from bs4 import BeautifulSoup
import markdown

ROOT = Path(__file__).resolve().parent
NAMES = """commercial gameplay agents world economy social storm content experience
architecture contracts development observation qa release roadmap records agent-frameworks preview rescue planning callings harbors watch guild pledges delivery wishes surveys tactics installation rounds recovery post evidence fair services next travelers departure climate council crossing feelings care pharmacy caves living villages society eras platform frontier rc trades letters armory reserves hazards forum satchel catalog outposts petitions tools events finds waybills questions envoys pupils rangers signals echoes stations goals save drydock defects pilotage lifeboat components mentor backups controls study display recap trial handoff crossing-seasons review sunletters tidewilds""".split()
PAGES = {"README.md": "home"}
PAGES.update({f"{n:02d}-{name}.md": f"ch{n:02d}" for n, name in enumerate(NAMES, 1)})

SHELL = r"""<!doctype html>
<html lang="zh-CN"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; base-uri 'none'">
<title>灵野 · 设计与开发知识库</title>
<style>
*{box-sizing:border-box}html{scroll-padding-top:24px}
body{margin:0;background:#f7f6f0;color:#213a35;font:16px/1.85 "Microsoft YaHei UI","PingFang SC",sans-serif}
aside{background:#11342f;color:#e8f1df;position:fixed;inset:0 auto 0 0;width:296px;padding:25px 18px;overflow:auto;scrollbar-width:thin}
.brand{font:700 26px/1.4 Georgia,"STSong",serif;letter-spacing:3px;color:#f6d18a}
.brand small{font:12px/1.5 monospace;display:block;letter-spacing:2px;color:#c0d2c2}
input,button{font:inherit;border:1px solid #9bb9a7;padding:6px 10px;border-radius:6px}
button{cursor:pointer;color:inherit;background:transparent;font-size:13px}
input{width:100%;background:#fffdf6;color:#10342d;margin-top:20px;font-size:14px}
.jump{display:flex;gap:6px;flex-wrap:wrap;margin:4px 0 12px}.jump a{font-size:13px;color:#fee5b5;text-decoration:underline;text-underline-offset:4px;padding:3px}
#count{font-size:12px;color:#c9ded5;padding:6px 2px}
nav a{display:block;color:#e7f0e9;text-decoration:none;padding:6px 8px;font-size:14px;border-radius:4px;line-height:1.7}
nav{min-height:0;overflow:auto;flex:1} @media(min-width:821px){aside{display:flex;flex-direction:column}aside>input{flex-shrink:0}}
nav a:hover,nav a.active{background:#26554b;color:#ffde9e}
nav a.active{border-left:3px solid #efc77e}
main{margin-left:296px;padding:0 clamp(21px,5vw,88px) 80px;max-width:1510px}
article{max-width:1060px;margin:auto;padding-top:40px}
.meta{font:13px monospace;letter-spacing:2px;color:#6a7060;border-bottom:1px solid #c5cdbd;padding:0 0 15px}
h1,h2,h3{line-height:1.4;text-wrap:balance;color:#113e34}
h1{font:700 clamp(26px,3vw,42px)/1.35 Georgia,"STSong",serif;margin:22px 0}
h2{font-size:22px;margin:39px 0 12px;border-left:4px solid #ba8131;padding-left:12px}
h3{font-size:17px;margin-top:25px}a{color:#08695e;text-underline-offset:4px}
p,li,td{overflow-wrap:anywhere}li+li{margin-top:7px}
.table{overflow:auto;margin:18px 0;border:1px solid #d7dece;border-radius:8px}
table{border-collapse:collapse;font-size:14px;line-height:1.65;background:#fff;width:100%;min-width:540px}
th,td{text-align:left;vertical-align:top;padding:10px 12px;border-bottom:1px solid #e3e6da}
th{background:#23564a;color:#fff}tr:nth-child(even){background:#edf2e8}
td:first-child{font-weight:600;min-width:92px;color:#23473b}
pre,blockquote{padding:15px 19px;border-radius:7px;margin:18px 0}
pre{background:#183e36;color:#f3f3de;overflow:auto;font:14px/1.7 Consolas,monospace}
blockquote{background:#fff1d6;border-left:4px solid #bb853b}
footer{border-top:1px solid #c5cdbd;margin-top:40px;padding-top:20px;display:flex;gap:17px;flex-wrap:wrap;justify-content:space-between;font-size:14px}
mark{background:#ffe08b}#results{max-width:1050px;padding-top:20px}#results a{display:block;font-weight:700}
#results p{margin:0 0 18px;color:#52685d;font-size:14px}
[hidden]{display:none!important}
@media(max-width:820px){aside{position:relative;width:100%;padding:14px 18px}nav{max-height:145px;overflow:auto}main{margin:0;padding:0 16px 48px}article{padding-top:24px}.brand small{display:inline;margin-left:10px}input{margin-top:10px}}
@page{size:A4;margin:16mm}
@media print{aside,footer,#results{display:none!important}body{background:white;font:10pt/1.5 "Microsoft YaHei",sans-serif}main{margin:0;padding:0}article,article[hidden]{display:block!important;padding:0;break-before:page}article:first-of-type{break-before:auto}h1,h2,h3{break-after:avoid}tr,pre{break-inside:avoid}table{min-width:0;font-size:9pt}.table{overflow:visible;border:0}td,th{border:1px solid #bac6ba;padding:5px}td:first-child{min-width:0}th,pre{color:#183e36;background:#eee}pre{white-space:pre-wrap;overflow-wrap:anywhere}}
</style></head><body>
<aside><div class="brand">灵野 <small>SOULWILD / DESIGN + DEV</small></div>
<input id="query" type="search" placeholder="搜索全文，例如 顺延、E07、预算" aria-label="搜索知识库">
<div id="count" aria-live="polite">@@COUNT@@ 个专题 · @@BUILD@@ 内部试玩</div>
<div class="jump"><a href="#ch94">潮境远征</a><a href="#ch93">绿色太阳</a><a href="#ch92">候选评审</a><a href="#ch91">存档保护</a><a href="#ch90">构建交接</a></div>
<nav aria-label="知识库目录">@@NAV@@</nav>
<p><button id="print">打印全册 / 另存 PDF</button></p></aside>
<main><div id="results" hidden></div>@@BODY@@</main>
<script>
const pages=[...document.querySelectorAll('article')],links=[...document.querySelectorAll('nav a')];
const q=document.getElementById('query'),res=document.getElementById('results'),count=document.getElementById('count');
const rows=pages.flatMap((p,i)=>[...p.querySelectorAll('h1,h2,h3,p,li,tr,pre')].filter(n=>!n.closest('footer')).map((n,j)=>{
  n.id=p.id+'-'+j;return {i,id:n.id,txt:n.textContent.replace(/\s+/g,' ').trim()};
}));
function openPage(){
 const target=document.getElementById(location.hash.slice(1));
 const active=target?.closest('article')||pages[0];
 q.value='';res.hidden=true;count.textContent='@@COUNT@@ 个专题 · @@BUILD@@ 内部试玩';
 pages.forEach(p=>p.hidden=p!==active);links.forEach((a,i)=>a.classList.toggle('active',pages[i]===active));
 const selected=links[pages.indexOf(active)],menu=selected.parentElement;
 if(innerWidth>820){
   const top=selected.getBoundingClientRect().top, bottom=selected.getBoundingClientRect().bottom;
   if(top<menu.getBoundingClientRect().top||bottom>menu.getBoundingClientRect().bottom)menu.scrollTop+=top-menu.getBoundingClientRect().top-50;
 }
 document.title=active.querySelector('h1').textContent+' · 灵野知识库';
 if(target&&target!==active&&active.contains(target))target.scrollIntoView();
 else if(innerWidth<=820 && location.hash)active.scrollIntoView();else scrollTo(0,0);
}
q.oninput=()=>{
 const term=q.value.trim().toLowerCase();if(!term){openPage();return}
 pages.forEach(p=>p.hidden=true);res.hidden=false;res.replaceChildren();
 const matches=rows.filter(r=>r.txt.toLowerCase().includes(term));
 count.textContent=matches.length+' 处匹配 · 单击跳到原文';
 for(const r of matches){
   const a=document.createElement('a'),p=document.createElement('p'),m=document.createElement('mark');
   a.textContent=links[r.i].textContent;a.href='#'+r.id;
   const k=r.txt.toLowerCase().indexOf(term);
   m.textContent=r.txt.slice(k,k+term.length);
   p.append(r.txt.slice(Math.max(0,k-46),k),m,r.txt.slice(k+term.length,k+term.length+86));
   res.append(a,p);
 }
 if(!matches.length)res.textContent='未找到相关内容。可试试岛名、工单号或英文接口名。';
 scrollTo(0,0);
};
document.addEventListener('click',e=>{const a=e.target.closest('a');if(a&&a.hash&&a.hash===location.hash&&a.getAttribute('href').startsWith('#'))openPage()});
document.getElementById('print').onclick=()=>window.print();
addEventListener('hashchange',openPage);openPage();
</script></body></html>
"""

def render():
    project=(ROOT.parent/"desktop"/"Soulwild.csproj").read_text(encoding="utf-8")
    [version]=re.findall(r"<Version>(\d+\.\d+\.\d+)</Version>",project)
    assert f"**{version} 试玩版**" in (ROOT/"README.md").read_text(encoding="utf-8")
    nav, parts, heads = [], [], {}
    for filename, slug in PAGES.items():
        raw = (ROOT / filename).read_text(encoding="utf-8")
        assert raw.count(chr(96) * 3) % 2 == 0, filename
        content = markdown.markdown(raw, extensions=["tables", "fenced_code", "sane_lists"])
        soup = BeautifulSoup(content, "html.parser")
        assert len(soup.select("h1")) == 1, filename
        assert not soup.select("script,iframe,img,object,embed,style"), filename
        title = soup.h1.get_text(strip=True)
        label = "00　总目录" if slug == "home" else "01　商业版开发定义" if slug == "ch01" else title
        heads[slug] = html.escape(label)
        nav.append(f'<a href="#{slug}">{heads[slug]}</a>')
        for a in soup.select("a[href]"):
            url = a["href"]
            if url in ("field-090/playtest.html","field-090-2/playtest.html","field-090-3/playtest.html","field-090-4/playtest.html","qa/actors-090/notes.html") or url in {
                "qa/rc390-landing.png",
                "field-0100/playtest.html",
                "field-0100-2/playtest.html",
                "field-0100-3/playtest.html",
                "field-0100-4/playtest.html",
                "field-0100-5/playtest.html",
                *(f"qa/pharmacy-0100/{name}" for name in ("review.json","branches.json","matrix.json","supply.json","ferry.html")),
                *(f"qa/care-0100/{name}" for name in ("review.json","decision.json","branches.json","matrix.json","care.html")),
                *(f"qa/feelings-0100/{name}" for name in ("review.json","rest.json","matrix.json","pair.json","crews.json","mood.html")),
                *(f"qa/crossing-0100/{name}" for name in ("branches.json","matrix.json","review.json","pier.html")),
                *(f"qa/council-0100/{name}" for name in ("pair.json","matrix.json","review.json","companions.json","council.html"))
            } or url in {
                f"qa/climate-090/{name}" for name in
                ("live-0.png","live-1.png","live-2.png","live-3.png","year.png","snow.png","review.json","calendar.html","matrix.json")
            } or url in {
                f"qa/departure-090/{name}" for name in
                ("route-0.png","route-1.png","route-2.png","compare.png","review.json")
            } or url in {
                f"qa/{folder}/{name}" for folder in ("shore-090","actors-090") for name in
                ("islands.png","start.png","coast.png","trail.png","night.png","storm.png","review.json","actors.png")
            }:
                assert (ROOT/url).is_file()
                continue
            if url in ("routes.html","routes-089.html","routes-088.html","playtest.html","field-086/playtest.html","field-089/playtest.html","field-088/playtest.html","field-087-r2/playtest.html","scene-sheet.png","music-sampler.wav"):
                assert (ROOT/url).is_file()
                continue
            if url.startswith("https://"):
                a["target"] = "_blank"
                a["rel"] = "noopener noreferrer"
            else:
                assert url in PAGES, (filename, url)
                a["href"] = "#" + PAGES[url]
        for table in soup.select("table"):
            table.wrap(soup.new_tag("div", attrs={"class": "table"}))
            width = len(table.select("thead th"))
            assert all(len(row.select("td")) == width for row in table.select("tbody tr"))
        for block in soup.select("code.language-json"):
            json.loads(block.get_text())
        parts.append((slug, str(soup)))
    pages = []
    for i, (slug, content) in enumerate(parts):
        prev = '<a href="#home">总目录</a>' if i < 2 else f'<a href="#{parts[i-1][0]}">← {heads[parts[i-1][0]]}</a>'
        nxt = f'<a href="#{parts[i+1][0]}">{heads[parts[i+1][0]]} →</a>' if i+1<len(parts) else '<a href="#home">返回总目录</a>'
        pages.append(f'<article id="{slug}"><div class="meta">SOULWILD　/　{i:02d}　·　0.1.0 → 1.0</div>{content}<footer>{prev}{nxt}</footer></article>')
    return SHELL.replace("@@BUILD@@",version).replace("@@COUNT@@", str(len(NAMES))).replace("@@NAV@@", "".join(nav)).replace("@@BODY@@", "\n".join(pages))

if __name__ == "__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args=parser.parse_args()
    out=ROOT/"index.html"
    data=render()
    if args.check:
        if not out.exists() or out.read_text(encoding="utf-8")!=data:
            sys.exit("index.html is stale")
    else:
        out.write_text(data,encoding="utf-8")
    print(f"OK: {len(PAGES)} articles, {len(data.encode('utf-8'))} bytes")

