"""Create a local OCI layout for the two static musl executables without a daemon."""
import gzip,hashlib,io,json,tarfile
from pathlib import Path
out=Path('dist/oci')
blobs=out/'blobs/sha256'
blobs.mkdir(exist_ok=True,parents=True)
def sha(data):
    return 'sha256:'+hashlib.sha256(data).hexdigest()
def serialize(x):
    return json.dumps(x,sort_keys=True,separators=(',',':')).encode()
def blob(data,kind):
    if isinstance(data,dict):
        data=serialize(data)
    digest=sha(data)
    (blobs/digest[7:]).write_bytes(data)
    return {'mediaType':'application/vnd.oci.image.'+kind,'digest':digest,'size':len(data)}
def read(desc):
    data=(blobs/desc['digest'][7:]).read_bytes()
    assert sha(data)==desc['digest'] and len(data)==desc['size']
    return data
def image(arch,platform):
    payload=(Path('target')/(arch+'-unknown-linux-musl')/'release/ctp').read_bytes()
    assert payload.startswith(b'\x7fELF') and int.from_bytes(payload[18:20],'little')=={'amd64':62,'arm64':183}[platform]
    layer=io.BytesIO()
    with tarfile.open(fileobj=layer,mode='w',format=tarfile.USTAR_FORMAT) as tar:
        info=tarfile.TarInfo('state')
        info.mode=0o700
        info.uid=info.gid=65532
        info.type=tarfile.DIRTYPE
        tar.addfile(info)
        info=tarfile.TarInfo('ctp')
        info.mode=0o755
        info.size=len(payload)
        tar.addfile(info,io.BytesIO(payload))
    raw=layer.getvalue()
    config=blob({'architecture':platform,'os':'linux','config':{'User':'65532:65532','Env':['CTP_HOME=/state'],'Entrypoint':['/ctp'],'Cmd':['proxy'],'WorkingDir':'/'},'rootfs':{'type':'layers','diff_ids':[sha(raw)]}},'config.v1+json')
    item=blob(gzip.compress(raw,mtime=0),'layer.v1.tar+gzip')
    manifest=blob({'schemaVersion':2,'mediaType':'application/vnd.oci.image.manifest.v1+json','config':config,'layers':[item]},'manifest.v1+json')
    manifest['platform']={'architecture':platform,'os':'linux'}
    assert gzip.decompress(read(item))==raw
    assert json.loads(read(config))['rootfs']['diff_ids']==[sha(raw)]
    assert json.loads(read(manifest))['layers']==[item]
    size=sum(d['size'] for d in (config,item,manifest))
    print(f'{platform} OCI compressed {size:,} bytes, unpacked layer {len(raw):,} bytes')
    return manifest
index={'schemaVersion':2,'mediaType':'application/vnd.oci.image.index.v1+json','manifests':[image('x86_64','amd64'),image('aarch64','arm64')]}
index_desc=blob(index,'index.v1+json')
index_desc['annotations']={'org.opencontainers.image.ref.name':'0.1.0'}
(out/'oci-layout').write_bytes(serialize({'imageLayoutVersion':'1.0.0'}))
(out/'index.json').write_bytes(serialize({'schemaVersion':2,'manifests':[index_desc]}))
with tarfile.open('dist/ctp-oci.tar','w') as tar:
    for p in sorted(out.iterdir()):tar.add(p,arcname=p.name)
