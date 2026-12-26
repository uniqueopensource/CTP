// Build a single file suitable for Firebase clean URLs and disconnected use.
import {readFileSync,writeFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
import {join} from 'node:path'
const dir=process.argv[2]||'dist/web/ctp'
const read=name=>readFileSync(join(dir,name),'utf8').replaceAll('\r\n','\n')
const script=read('app.js'),css=read('style.css')
const hash=body=>"'sha256-"+createHash('sha256').update(body).digest('base64')+"'"
if(/<\/script/i.test(script)||/<\/style/i.test(css))throw Error('Unexpected embedded HTML')
const repo='https://github.com/uniqueopensource/CTP'
const site='https://uniqueopensource.github.io/CTP/'
const html=read('index.html')
 .replace('script-src \'self\'',()=> 'style-src '+hash(css)+'; script-src '+hash(script))
 .replace('<link rel="stylesheet" href="./style.css">',()=>'<style>'+css+'</style>')
 .replace('<script src="./app.js" defer></script>',()=>'<script>'+script+'</script>')
 .replace('./CTP-1.0.md',repo+'/blob/v0.1.0/spec/CTP-1.0.md')
 .replace('<head>',()=>'<head>\n<meta name="description" content="Mask sensitive text, fold repeated lines and expand local references with CTP. Try it in your browser or connect an MCP client."><link rel="canonical" href="'+site+'">')
 .replace('<footer>',()=>'<footer><a href="'+site+'mcp.html">Install MCP</a><a href="'+site+'CTPguide.pdf">User guide</a><a href="'+site+'demo.html">Video demo</a><a href="'+site+'privacy.html">Extension privacy</a></footer><footer>')
writeFileSync(process.argv[3]||'dist/ctp.html',html)
