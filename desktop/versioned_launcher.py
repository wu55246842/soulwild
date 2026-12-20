"""Stamp the Windows file and product versions from the actual build name."""
import subprocess,re,json
def inspect(exe):
    ps="$v=(Get-Item -LiteralPath $env:SOULWILD_VERSION_EXE).VersionInfo;@($v.ProductVersion,$v.FileVersion)|ConvertTo-Json -Compress"
    import os
    env=dict(os.environ,SOULWILD_VERSION_EXE=str(exe))
    env.pop("OPENROUTER_API_KEY",None)
    return json.loads(subprocess.check_output(["powershell.exe","-NoProfile","-NonInteractive","-Command",ps],env=env))
def publish(root,version,output):
    assert re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:-[a-z0-9.]+)?",version)
    subprocess.run(["dotnet","publish","desktop/Soulwild.csproj","-c","Release","--no-restore","--nologo","-o",str(output),
                    "-p:Version="+version,"-p:IncludeSourceRevisionInInformationalVersion=false"],check=True,cwd=root)
    versions=inspect(output/"Soulwild.exe")
    if versions!=[version,version.split("-")[0]+".0"]:raise RuntimeError(versions)
    print("Verified Windows versions",versions)
