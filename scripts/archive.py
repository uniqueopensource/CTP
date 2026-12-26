"""Stage one compiled target for the release job."""
from pathlib import Path
import sys,tarfile,zipfile,json,shutil
target=sys.argv[1]
d=Path('target')/target/'release'
out=Path('artifacts')
out.mkdir(exist_ok=True)
win='windows' in target
mac='apple' in target
exe='ctp.exe' if win else 'ctp'
name='ctp-0.1.0-'+target
def archive(name,paths):
    if win:
        with zipfile.ZipFile(out/(name+'.zip'),'w',compression=zipfile.ZIP_DEFLATED) as dest:
            for path in paths:dest.write(path,path.name)
    else:
        with tarfile.open(out/(name+'.tar.gz'),'w:gz') as dest:
            for path in paths:dest.add(path,arcname=path.name)
license_files=[Path('LICENSE-MIT'),Path('LICENSE-APACHE')]
archive(name,[d/exe,*license_files])
libs=[p for p in d.iterdir() if p.name in ('libctp.so','libctp.dylib','libctp.a','ctp.dll','ctp.dll.lib','ctp.lib')]
if not libs:raise RuntimeError('missing FFI')
archive('ffi-'+name,[*libs,Path('crates/ctp-ffi/ctp.h'),*license_files])
if 'linux-gnu' not in target:
    osname='win32' if win else 'darwin' if mac else 'linux'
    arch='arm64' if target.startswith('aarch64') else 'x64'
    folder=out/('npm-'+osname+'-'+arch)
    folder.mkdir(exist_ok=True)
    shutil.copy2(d/exe,folder/exe)
    (folder/'package.json').write_text(json.dumps(dict(name='@uniqueoss/ctp-'+osname+'-'+arch,version='0.1.0',os=[osname],cpu=[arch],license='MIT OR Apache-2.0',repository='github:uniqueopensource/CTP')))
