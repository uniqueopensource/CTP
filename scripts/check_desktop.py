"""Check native MCPB downloads against the exact, verified npm package bytes."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys
import tarfile
import tempfile
import zipfile

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def sums(filename):
    return {name:digest for digest,name in
            (line.split() for line in Path(filename).read_text().splitlines())}

meta = json.loads(Path('docs/desktop.json').read_text())
bundles = sums('docs/MCPB-SHA256SUMS')
archives = sums('reports/SHA256SUMS')
assert len(bundles)==len(meta['packages'])==5
for platform, expected in meta['packages'].items():
    name = f'ctp-{meta["version"]}-{platform}.mcpb'
    built = Path('dist/desktop')/name
    original = Path(sys.argv[1])/('uniqueoss-ctp-'+platform+'-'+meta["version"]+'.tgz')
    assert sha(built)==bundles[name]==expected['bundle']
    assert sha(original)==archives[original.name]==expected['digest']
    with zipfile.ZipFile(built) as z, tempfile.TemporaryDirectory() as tmp:
        assert not z.testzip()
        m=json.loads(z.read('manifest.json'))
        exe='server/ctp.exe' if platform=='win32-x64' else 'server/ctp'
        assert m['server']['entry_point']==exe
        assert m['server']['mcp_config']=={'command':'${__dirname}/'+exe,'args':['mcp']}
        assert z.getinfo(exe).external_attr >> 16 == 0o100755
        assert set(z.namelist())=={exe,'manifest.json','icon.png','LICENSE-APACHE','LICENSE-MIT'}
        with tarfile.open(original) as src:
            assert src.extractfile(exe.replace('server/','package/')).read()==z.read(exe)
        z.extractall(tmp)
        subprocess.run([sys.argv[2],'validate',str(Path(tmp)/'manifest.json')],check=True)
        print('PASS',platform,'manifest, executable mode and exact native binary',flush=True)
