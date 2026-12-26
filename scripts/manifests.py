"""Only emit manifests when every binary is present. Use actual archive digests."""
from pathlib import Path
import sys,hashlib,json,shutil
d=Path(sys.argv[1] if len(sys.argv)>1 else 'artifacts')
target=d/'manifests'
target.mkdir(exist_ok=True)
def sha(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
files={p.name:sha(p) for p in sorted(d.iterdir()) if p.is_file() and p.name!='SHA256SUMS'}
for t in ['aarch64-apple-darwin','x86_64-apple-darwin','aarch64-unknown-linux-musl','x86_64-unknown-linux-musl','aarch64-unknown-linux-gnu','x86_64-unknown-linux-gnu']:
    if 'ctp-0.1.0-'+t+'.tar.gz' not in files:raise ValueError('missing '+t)
name='ctp-0.1.0-x86_64-pc-windows-msvc.zip'
url='https://github.com/uniqueopensource/CTP/releases/download/v0.1.0/'+name
digest=files[name]
(target/'ctp.json').write_text(json.dumps(dict(version='0.1.0',description='Context Transport Protocol',homepage='https://uniqueoss.com/ctp',license='MIT OR Apache-2.0',url=url,hash=digest,bin='ctp.exe'),indent=2))
(target/'UniqueOSS.CTP.yaml').write_text(f"""PackageIdentifier: UniqueOSS.CTP
PackageVersion: 0.1.0
PackageLocale: en-US
Publisher: UniqueOSS
PackageName: CTP
License: MIT OR Apache-2.0
ShortDescription: Pack and mask context locally with verifiable receipts.
Installers:
  - Architecture: x64
    InstallerType: zip
    NestedInstallerType: portable
    NestedInstallerFiles:
      - RelativeFilePath: ctp.exe
        PortableCommandAlias: ctp
    InstallerUrl: {url}
    InstallerSha256: {digest.upper()}
ManifestType: singleton
ManifestVersion: 1.6.0
""")
formula=Path('Formula/ctp.rb').read_text()
hashes={k:v for k,v in files.items() if k.startswith('ctp-0.1.0-') and k.endswith('.tar.gz')}
(target/'ctp.rb').write_text(formula.replace('JSON.parse(File.read(File.join(__dir__, "ctp.sha256.json")))',json.dumps(hashes).replace('": ','" => ')))
(target/'ctp.sha256.json').write_text(json.dumps(hashes,indent=2))
archive=Path(shutil.make_archive(str(d/'distribution'),'zip',target))
files[archive.name]=sha(archive)
(d/'SHA256SUMS').write_text(''.join(f'{v}  {k}\n' for k,v in sorted(files.items())))
