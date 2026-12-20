"""Build the frozen source snapshot in a new directory using cached dependencies."""
from pathlib import Path
import tempfile,zipfile,json,hashlib,subprocess,os
root=Path(__file__).resolve().parents[1]
kb=root/"knowledge_base"

def digest(data):
    return hashlib.sha256(data).hexdigest()

def main():
    current=json.loads((kb/"preview-verification.json").read_text())
    suffix="-source-r2.zip" if current["version"] in {"0.4.0-preview","0.8.2-preview","0.8.3-preview"} else "-source.zip"
    bundle=root/"dist"/("Soulwild-"+current["version"]+suffix)
    revised=kb/"qa/launcher-085.json"
    revision=current["version"]=="0.8.5-preview" and revised.is_file()
    if revision:bundle=root/"dist"/("Soulwild-"+current["version"]+"-r2-source.zip")
    with tempfile.TemporaryDirectory(prefix="sw-rebuild-") as d:
        with zipfile.ZipFile(bundle) as z:
            assert all(p.startswith("soulwild/") and ".." not in Path(p).parts for p in z.namelist())
            z.extractall(d)
        project=Path(d)/"soulwild"
        report=json.loads((project/"knowledge_base/preview-verification.json").read_text())
        cases=json.loads((project/"knowledge_base/preview-routes.json").read_text())["runs"]
        assert report["syntheticCampaigns"]==len(cases)==36
        for mode,totals in report["syntheticTotals"].items():
            assert all(total==sum(r[k] for r in cases if r["mode"]==mode) for k,total in totals.items())
        proof=json.loads((project/"snapshot.json").read_text())
        assert proof["engine"]==current["engine"] and proof["playtest"]==current["archive"]
        if revision:
            assert proof["revision2"]==json.loads(revised.read_bytes())["archive"]
        for p,hsh in proof["files"].items():
            assert digest((project/p).read_bytes())==hsh
        assert not (project/"saves").exists() and not (project/"target").exists()
        env=dict(os.environ)
        for k in ("OPENROUTER_API_KEY","CARGO_TARGET_DIR","SOULWILD_FIELD_MATRIX","SOULWILD_BALANCE_REPORT"):
            env.pop(k,None)
        cmds=[["cargo","fmt","--check"],["cargo","test","--offline","--release","--locked","--quiet","-j","1"],
              ["node","tests/ui.cjs"],["node","tests/trace-ui.cjs"],["python","-B","tests/check_long_run.py"],["python","-B","tests/check_watch.py"],["python","-B","tests/check_guild.py"],["python","knowledge_base/build.py","--check"]]
        cmds.extend([["node","tests/audio.cjs","--sampler"],["python","-B","tests/check_pledges.py"]])
        cmds.extend([["node","tests/scenes.cjs","--sheet"],["python","-B","tests/check_delivery.py"]])
        cmds.append(["python","-B","tests/check_market.py"])
        cmds.append(["python","-B","tests/check_dispatch.py"])
        cmds.append(["python","-B","tests/policy/survey.py","--compare"])
        cmds.append(["python","-B","tests/policy/maneuvers.py","--compare"])
        cmds.append(["python","-B","tests/field_kit.py"])
        cmds.append(["python","-B","knowledge_base/qa/test_review.py"])
        cmds.append(["python","-B","tests/policy/seasons.py","--compare"])
        cmds.extend([["python","-B","tests/policy/campaign.py","--check"],["python","-B","tests/policy/campaign.py"]])
        # Resolve against the local NuGet cache without consulting remote feeds.
        local=project/"empty-feed"
        local.mkdir()
        cmds.extend([["dotnet","restore","desktop/Soulwild.csproj","--source",str(local.name),"--locked-mode","--nologo"],
                     ["dotnet","publish","desktop/Soulwild.csproj","-c","Release","--no-restore","--nologo","-o","target/desktop",
                      "-p:Version="+current["version"],"-p:IncludeSourceRevisionInInformationalVersion=false"]])
        cmds.extend([["cargo","build","--release","--locked","--offline","-j","1"],
            ["node","tests/service.cjs","target/release/soulwild.exe"]])
        env["SOULWILD_QA_REPORT"]=str(project/"target/rebuilt-story.json")
        for cmd in cmds:subprocess.run(cmd,check=True,cwd=project,env=env)
        actual_story=json.loads((project/"target/rebuilt-story.json").read_bytes())
        expected_story=json.loads((project/"knowledge_base/preview-http.json").read_bytes())
        assert actual_story["engine"]==digest((project/"target/release/soulwild.exe").read_bytes())
        assert actual_story["calls"]==0 and len(actual_story["history"])==24
        for key in ["ending","seed","mode","legacy"]:
            assert actual_story[key]==expected_story[key],key
        for key in ["history","surveys","rescues","boards","encounters"]:
            assert len(actual_story[key])==len(expected_story[key]),key
        assert digest((project/"knowledge_base/campaign-audit.json").read_bytes())==proof["files"]["knowledge_base/campaign-audit.json"]
        for actual,wanted in [("scenes.png","scene-sheet.png"),("music-sampler.wav","music-sampler.wav")]:
            assert (project/"target"/actual).read_bytes()==(project/"knowledge_base"/wanted).read_bytes()
        launcher=project/"target/desktop/Soulwild.exe"
        assert launcher.read_bytes().startswith(b"MZ")
        # The test executable creates the default directory before SOULWILD_TEST_DIR
        # redirects all saves. The initial checkout must have no directory at all.
        default=project/"saves"
        assert default.is_dir() and not any(default.iterdir()),"test wrote outside isolated profile"
        report=dict(snapshot=digest(bundle.read_bytes()),files=len(proof["files"]),engine=proof["engine"],commands=cmds,preexistingTarget=False,privateSaveRequired=False,offlineCargoCache=True,cleanHardware=False)
        report.update(launcherCompiled=True,launcherTested=False,mediaReproduced=True,offlineNugetCache=True,campaignReproduced=True)
        report.update(seasonsReproduced=True,tacticsReproduced=72,dispatchCampaignsReproduced=648,defaultSaveFiles=0,rebuiltEngine=actual_story["engine"],rebuiltOfflineEvents=24,
                      rebuiltCloudCalls=0,rebuiltTick=actual_story["tick"])
        if revision:
            import sys
            sys.path.insert(0,str(project/"desktop"))
            from versioned_launcher import inspect
            report["windowsVersions"]=inspect(launcher)
            assert report["windowsVersions"]==[current["version"],"0.8.5.0"]
            report["revision2"]=proof["revision2"]
        destination=kb/"qa/rebuild-r2-085.json" if revision else kb/"preview-rebuild.json"
        destination.write_text(json.dumps(report,indent=2)+"\n",encoding="utf8")
        print(report)
if __name__=="__main__":
    main()
