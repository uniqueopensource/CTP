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
const html=read('index.html')
 .replace('script-src \'self\'',()=> 'style-src '+hash(css)+'; script-src '+hash(script))
 .replace('<link rel="stylesheet" href="./style.css">',()=>'<style>'+css+'</style>')
 .replace('<script src="./app.js" defer></script>',()=>'<script>'+script+'</script>')
 .replace('./CTP-1.0.md',repo+'/blob/v0.1.0/spec/CTP-1.0.md')
 .replace('<footer>',()=>'<footer><a href="'+repo+'/blob/main/docs/CTPguide.pdf">User guide</a><a href="'+repo+'/raw/refs/heads/main/docs/CTPdemo.mp4">Video demo</a></footer><footer>')
writeFileSync(process.argv[3]||'dist/ctp.html',html)
