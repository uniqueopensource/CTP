import {session,mark,transform,now} from '../shared'
import type {Envelope} from '../npm-cli/index'
import {validateCounts} from '../../scripts/counts'
const el=(id:string)=>document.getElementById(id)!
const input=el('input') as HTMLTextAreaElement
const file=el('file') as HTMLInputElement
const sample=el('sample') as HTMLSelectElement
const examples:Record<string,string>={
 logs:Array.from({length:24},(_,i)=>`09:16:${String(i).padStart(2,'0')} INFO  job ${410+i} completed on worker 04`).join('\n')+'\n09:16:24 WARN  Retry limit reached\n09:16:25 ERROR  Notify ops@example.test',
 json:JSON.stringify(Array.from({length:16},(_,i)=>({id:i+1,region:'South',status:'ready',owner:'team@example.test',active:true})),null,2),
 code:'fn sync() {\n'+Array.from({length:18},(_,i)=>`    queue.send(${i})?;`).join('\n')+'\n}',
 table:'city,region,unit\n'+'Bengaluru,South,Studio\nHyderabad,South,Office\n'.repeat(20),
 html:'<html><script>'+'console.log(1);'.repeat(32)+'</script><main><h1>Support</h1><p>help@example.test</p></main></html>',
 privacy:'Email dev@example.test from 192.0.2.20 and copy dev@example.test.'
}
let mode='pack+shield',ctx=session(),result:Envelope|undefined,wire=''
const notify=(s:string)=>{el('notice').textContent=s;el('notice').hidden=!s}
function show(text:string,title:string){
 el('view').textContent=title;mark(el('output'),text)
 el('out').textContent='~'+Math.ceil(new TextEncoder().encode(text).length/4)+' tokens'
}
function refresh(){
 ctx.free();ctx=session();result=undefined
 notify(mode==='pack'?'Pack does not mask private data. Review before copying.':'')
 try{
  const start=performance.now();const e=transform(ctx,input.value,mode)
  const ms=performance.now()-start;validateCounts(e);wire=JSON.stringify(e);result=e
  const s=e.stats
  el('in').textContent='~'+s.est_tokens_in+' tokens'
  el('saved').textContent=s.savings_pct+'%'
  document.querySelector('meter')!.value=Math.max(0,s.savings_pct)
  el('masked').textContent=String(s.masked_count)
  el('latency').textContent=ms.toFixed(2)+' ms'
  el('hash').textContent='SHA256 · '+String(e.receipt.hash_out).slice(0,18)+'…'
  el('receipt').textContent=JSON.stringify(e.receipt,null,2)
  el('cli').textContent=`ctp ${mode==='pack+shield'?'pipe':mode} input.txt --json --receipt proof.json -o context.json\nctp unpack context.json -o original.txt\nctp verify proof.json --input original.txt`
  ;(el('expand') as HTMLButtonElement).disabled=!e.pointers?.length
  show(e.payload,'Transformed')
 }catch{show('','Unavailable');notify('Unable to transform this input. The limit is 16 MiB.')}
}
function download(name:string,s:string){
 const link=document.createElement('a');link.download=name;link.href=URL.createObjectURL(new Blob([s],{type:'text/plain'}));link.click();setTimeout(()=>URL.revokeObjectURL(link.href),500)
}
for(const b of document.querySelectorAll<HTMLButtonElement>('[data-mode]'))b.onclick=()=>{
 mode=b.dataset.mode!
 document.querySelectorAll('[data-mode]').forEach(x=>x.setAttribute('aria-pressed',String(x===b)));refresh()
}
input.oninput=refresh
sample.onchange=()=>{input.value=examples[sample.value];refresh()}
el('clear').onclick=()=>{input.value='';refresh();input.focus()}
el('load').onclick=()=>file.click()
async function load(f?:File){
 if(!f)return
 if(f.size>16777216)return notify('Choose a text file up to 16 MiB.')
 try{input.value=new TextDecoder('utf-8',{fatal:true}).decode(await f.arrayBuffer());refresh()}catch{notify('Select a UTF8 text file.')}
}
file.onchange=()=>load(file.files?.[0])
document.ondragover=e=>e.preventDefault()
document.ondrop=e=>{e.preventDefault();load(e.dataTransfer?.files[0])}
el('restore').onclick=()=>{
 if(!result)return
 try{show(ctx.unpack(wire,now()),'Original restored');notify('Original values are visible. Copy now includes these values.')}catch{notify('Session expired. Edit the input to start again.')}
}
el('expand').onclick=()=>{
 if(!result)return
 const buf=new TextEncoder().encode(result.payload),dec=new TextDecoder()
 let pos=0,out=''
 try{
  for(const p of result.pointers??[]){out+=dec.decode(buf.slice(pos,p.start))+ctx.expand(p.digest,now());pos=p.end}
  show(out+dec.decode(buf.slice(pos)),'Expanded')
 }catch{notify('Session expired. Edit the input to start again.')}
}
el('copy').onclick=async()=>{
 try{await navigator.clipboard.writeText(el('output').textContent??'');el('copy').textContent='Copied';setTimeout(()=>el('copy').textContent='Copy',1400)}
 catch{notify('Select and copy the text manually.')}
}
el('download').onclick=()=>download('context.ctp.receipt.json',el('receipt').textContent??'')
el('commands').onclick=()=>download('commands.txt',el('cli').textContent??'')
input.value=examples.logs;refresh()
