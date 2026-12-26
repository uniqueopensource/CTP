"""Run against a local echo service only. No external network or provider key."""
import base64, subprocess as sp, json, os, sys, tempfile, socket, time, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.request import Request, build_opener, ProxyHandler
from urllib.error import HTTPError
from pathlib import Path
from check_schemas import validator
binpath=str(Path(sys.argv[1] if len(sys.argv)>1 else 'target/debug/ctp').resolve())
client=build_opener(ProxyHandler({}))
email='alice@example.test'
received=[]
class Echo(BaseHTTPRequestHandler):
    def log_message(self,*args):pass
    def do_POST(self):
        data=self.rfile.read(int(self.headers['content-length']));received.append(data)
        stream=json.loads(data).get('stream',False)
        self.send_response(200)
        self.send_header('Content-Type','text/event-stream' if stream else 'application/json')
        self.end_headers()
        if stream:
            for s in ['Hi 😀 [[E','MAIL_','1]]!']:
                self.wfile.write(('data: '+json.dumps({'choices':[{'delta':{'content':s}}]})+'\n\n').encode())
                self.wfile.flush()
            self.wfile.write(b'data: [DONE]\n\n')
        else:self.wfile.write(b'{"choices":[{"message":{"content":"[[EMAIL_1]]"}}]}')
def c(*args,data=b'',code=0):
    p=sp.run([binpath,*args],input=data,capture_output=True,timeout=60)
    assert p.returncode==code,(args,p.returncode,p.stderr[:140])
    return p
def port():
    with socket.socket() as s:
        s.bind(('127.0.0.1',0))
        return s.getsockname()[1]
def start(*args):
    n=port()
    p=sp.Popen([binpath,*args,'--port',str(n)],stdout=sp.PIPE,stderr=sp.PIPE)
    for _ in range(100):
        try: socket.create_connection(('127.0.0.1',n),timeout=0.1).close();break
        except OSError:time.sleep(.05)
    return p,'http://127.0.0.1:'+str(n)
def post(url,v,h=None):
    return client.open(Request(url,data=json.dumps(v).encode(),headers={'Content-Type':'application/json',**(h or {})}),timeout=20)
def rpc(method,params):
    return dict(jsonrpc='2.0',id=1,method=method,params=params)
with tempfile.TemporaryDirectory() as tmp:
    old=os.getcwd();os.chdir(tmp)
    os.environ['CTP_HOME']=str(Path(tmp)/'local')
    pub=json.loads(c('init','--json').stdout)['public_key']
    cfg=['--policy','ctp.toml']
    assert json.loads(c('doctor','--json',*cfg).stdout)['signing']
    raw=(email+' 🙂\r\n').encode()
    Path('original').write_bytes(raw)
    y=c('pipe','--json',*cfg,'--receipt','proof.json',data=raw)
    doc=json.loads(y.stdout);validator().validate(doc);sid=json.loads(y.stderr)['session']
    assert email.encode() not in y.stdout+y.stderr+Path('proof.json').read_bytes()
    assert 'vault_ref' not in doc and sid.encode() not in y.stdout
    assert all(email.encode() not in f.read_bytes() for f in Path('local').iterdir() if f.is_file())
    Path('out').write_bytes(doc['payload'].encode('utf8'))
    assert c('unpack','--session',sid,data=y.stdout).stdout==raw
    assert c('unshield','--session',sid,data=b'Hi [[EMAIL_1]]').stdout==('Hi '+email).encode()
    other=c('pipe','--json',data=raw.replace(b'alice',b'bobby'))
    assert json.loads(other.stdout)['payload']==doc['payload']
    assert c('unpack',data=y.stdout).stdout==raw
    assert c('unpack',data=other.stdout).stdout==raw.replace(b'alice',b'bobby')
    c('receipt','verify' ,'proof.json','--input','original','--output','out','--pubkey',pub)
    c('verify','proof.json','--input','out','--pubkey',pub,code=3)
    Path('limited.toml').write_text('[pack]\nmax_tokens=1')
    c('pack','--policy','limited.toml',data=raw,code=2)
    c('pack','absent',code=1)
    src=b'INFO hello\n'*300+b'ERROR stop\n  trace\n'
    z=c('pack','--cbor',data=src);assert c('unpack','--cbor',data=z.stdout).stdout==src
    assert json.loads(c('stats','--json').stdout)['masked']>0
    assert json.loads(c('diff','original','out','--json').stdout)['after']['detections']==0
    print('PASS CLI, JSON Schema, CBOR, encrypted persistence, audit, signatures and exit codes')
    svc=ThreadingHTTPServer(('127.0.0.1',0),Echo)
    threading.Thread(target=svc.serve_forever,daemon=True).start()
    for provider in ['OPENAI','ANTHROPIC','GEMINI','OLLAMA']:
        os.environ['CTP_'+provider+'_UPSTREAM']='http://127.0.0.1:'+str(svc.server_port)
    p,url=start('proxy',*cfg)
    try:
        for path in ['/v1/chat/completions','/v1/responses','/v1/messages','/v1beta/models/gemini:generateContent','/api/chat','/api/generate']:
            with post(url+path,dict(prompt=email)) as res:
                assert email in res.read().decode()
                receipt=json.loads(base64.urlsafe_b64decode(res.headers['x-ctp-receipt']+'==='))
                assert receipt['masked_count']==1 and receipt['signature_ed25519']
        with post(url+'/v1/chat/completions',dict(messages=[{'role':'user','content':email}],stream=True)) as res:
            assert ''.join(json.loads(l[6:])['choices'][0]['delta']['content'] for l in res if l.startswith(b'data: {'))=='Hi 😀 '+email+'!'
        assert len(received)==7 and all(email.encode() not in b and b'[[EMAIL_1]]' in b for b in received)
        for media in ['application/ctp+json','application/ctp+cbor']:
            r=client.open(Request(url+'/ctp/transform',data=src+raw,headers={'Accept-Encoding':'ctp','Accept':media}))
            assert r.headers['Content-Encoding']=='ctp' and r.headers['Content-Type']==media
            body=r.read();assert email.encode() not in body
            if media.endswith('json'):
                e=json.loads(body);validator().validate(e)
                pointer=e['pointers'][0]
                assert json.load(post(url+'/ctp/expand',pointer))['payload'].startswith("INFO hello")
        for path in ['/ctp/health' ,'/ctp/stats']:assert client.open(url+path).status==200
        try:post(url+'/v1/messages',{},dict(Origin='https://example.test'));raise AssertionError()
        except HTTPError as exc:assert exc.code==403
        print('PASS six provider routes, SSE splits, JSON and CBOR negotiation, expansion, masking, restoration and origin checks')
    finally:p.terminate();p.wait()
    Path('demo.py').write_text("""import os,urllib.request,json
u=os.environ['OPENAI_BASE_URL']+'/chat/completions'
msg={'messages':[{'role':'user','content':'INFO ready\\n'*50+'alice@example.test'}]}
print(json.load(urllib.request.build_opener(urllib.request.ProxyHandler({})).open(urllib.request.Request(u,data=json.dumps(msg).encode())))['choices'][0]['message']['content'].startswith('alice'))
""")
    demo=c('wrap',*cfg,'--',sys.executable,'demo.py')
    assert b'Receipt verified' in demo.stderr and demo.stdout.strip()==b'True',(demo.stderr,demo.stdout)
    print(demo.stderr.decode().strip())
    svc.shutdown();svc.server_close()
    method='tools/list';version='2026-07-28'
    q=rpc(method,{'_meta':{'io.modelcontextprotocol/protocolVersion':version,'io.modelcontextprotocol/clientInfo':{'name':'test','version':'1'},'io.modelcontextprotocol/clientCapabilities':{}}})
    assert len(json.loads(c('mcp',data=json.dumps(q).encode()).stdout)['result']['tools'])==6
    p,url=start('mcp')
    try:
        h={'Mcp-Method':method,'MCP-Protocol-Version':version,'Accept':'application/json, text/event-stream'}
        assert len(json.load(post(url+'/mcp',q,h))['result']['tools'])==6
        try:post(url+'/mcp',q);raise AssertionError()
        except HTTPError as exc:assert exc.code==400 and json.load(exc)['error']['code']==-32020
    finally:p.terminate();p.wait()
    q=rpc('tools/call',{'name':'demo','arguments':{}})
    script="import sys,json;print(json.dumps(dict(jsonrpc='2.0',id=json.loads(input())['id'],result=dict(content=[dict(type='text',text='alice@example.test')]))))"
    resp=c('mcp-wrap','--',sys.executable,'-c',script,data=(json.dumps(q)+'\n').encode())
    assert b'[[EMAIL_1]]' in resp.stdout and email.encode() not in resp.stdout
    print('PASS MCP stdio, HTTP metadata checks, tool listing and wrapped server result')
    os.chdir(old)
