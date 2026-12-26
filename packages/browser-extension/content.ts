import {session,now,transform,mark} from '../shared'
let ctx=session(),last=now(),enabled=false
type Box=HTMLTextAreaElement|HTMLElement
let active:Box|null=null
const host=document.createElement('div')
const ui=host.attachShadow({mode:'closed'})
ui.innerHTML=`<style>
:host{all:initial;position:fixed;bottom:16px;right:20px;z-index:2147483646;font:13px system-ui;color:#191e20}
div{max-width:min(340px,85vw);background:white;padding:11px;border:1px solid #aab5bb;border-radius:12px;box-shadow:0 6px 35px #00122022}
button{border:0;padding:8px 10px;border-radius:7px;background:#151919;color:white;cursor:pointer;font:inherit}
textarea,pre{box-sizing:border-box;width:100%;max-height:160px;overflow:auto;white-space:pre-wrap;overflow-wrap:anywhere;margin:8px 0;font:12px monospace}
pre{background:#f3f7f7;padding:6px}mark{background:#a7f3de}small{display:block;margin-top:6px}
</style><button id="open">CTP</button><div hidden><b>Local composer</b>
<textarea rows="4" placeholder="Paste here before inserting into the page"></textarea><pre></pre>
<button id="insert">Pack + Shield</button> <button id="toggle">Auto off</button> <button id="copy">Restore selection</button>
<small>Restored replies go to your clipboard only.</small></div>`
document.documentElement.append(host)
const panel=ui.querySelector('div')!,draft=ui.querySelector('textarea')!,preview=ui.querySelector('pre')!,status=ui.querySelector('small')!
function ensure(){
 if(now()-last>=1790){ctx.free();ctx=session();last=now()}
}
const text=()=>active instanceof HTMLTextAreaElement?active.value:active?.innerText??''
function show(s:string){
 ensure()
 try{const e=transform(ctx,s,'pack+shield');mark(preview,e.payload);status.textContent=`${e.stats.masked_count} masked · ${e.stats.savings_pct}% estimated savings`}
 catch{preview.textContent='Unable to transform this input. Sending blocked.'}
}
let clean=''
async function insert(s:string){
 if(!active||!s)return
 ensure()
 const e=transform(ctx,s,'pack+shield')
 clean=e.payload
 if(active instanceof HTMLTextAreaElement){
  Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value')!.set!.call(active,clean)
 }else{active.textContent=clean}
 active.dispatchEvent(new InputEvent('input',{bubbles:true,inputType:'insertReplacementText',data:clean}))
 draft.value='';panel.hidden=true
 const prev=await chrome.storage.local.get(['saved','masked'])
 await chrome.storage.local.set({saved:(prev.saved??0)+Math.max(0,e.stats.est_tokens_in-e.stats.est_tokens_out),masked:(prev.masked??0)+e.stats.masked_count})
}
function listen(id:string,cb:()=>unknown){
 ui.getElementById(id)!.onclick=(ev)=>{if(!ev.isTrusted)return;Promise.resolve(cb()).catch(()=>{panel.hidden=false;status.textContent='Operation unavailable. Review the text locally.'})}
}
listen('open',()=>{panel.hidden=!panel.hidden;if(!panel.hidden)show(draft.value||text())})
listen('insert',()=>insert(draft.value||text()))
listen('toggle',()=>{enabled=!enabled;ui.getElementById('toggle')!.textContent=enabled?'Auto on':'Auto off'})
listen('copy',async()=>{
 const s=getSelection()?.toString()||draft.value
 if(!s){status.textContent='Select a reply on the page or paste it above.';return}
 await navigator.clipboard.writeText(ctx.unshield(s,now()))
 status.textContent='Restored to clipboard. Keep this copy private.'
})
draft.oninput=()=>show(draft.value)
document.addEventListener('focusin',e=>{
 if(e.target instanceof HTMLElement&&e.target.matches('textarea,[contenteditable=true]')){
  active=e.target;clean=''
  const box=active.getBoundingClientRect()
  host.style.bottom=Math.max(12,Math.min(innerHeight-120,innerHeight-box.bottom+8))+'px'
  host.style.right=Math.max(12,innerWidth-box.right+12)+'px'
 }
},true)
document.addEventListener('input',e=>{if(e.target===active&&enabled&&text()!==clean){panel.hidden=false;show(text())}},true)
function guard(e:Event){
 if(!e.isTrusted||!enabled||!active||!text()||text()===clean)return
 e.preventDefault();e.stopImmediatePropagation();panel.hidden=false
 show(text());status.textContent='Review the preview and insert it before sending.'
}
window.addEventListener('keydown',e=>{if(e.target===active&&e.key==='Enter'&&!e.shiftKey&&!e.isComposing)guard(e)},true)
window.addEventListener('submit',e=>{if(e.target instanceof HTMLFormElement&&active&&e.target.contains(active))guard(e)},true)
window.addEventListener('click',e=>{if(e.target instanceof Element&&e.target.closest('button[type=submit],button[data-testid=send-button],button[aria-label*=Send]'))guard(e)},true)
window.addEventListener('pagehide',()=>ctx.free(),{once:true})
