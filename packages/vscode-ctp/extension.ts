import * as vscode from 'vscode'
import {spawn,ChildProcess} from 'node:child_process'
import type {Envelope} from '../npm-cli/index'
const exe=()=>vscode.workspace.getConfiguration('ctp').get<string>('binary','ctp')
function run(args:string[],text:string):Promise<{output:string,local:string}>{
 return new Promise((resolve,reject)=>{
  const proc=spawn(exe(),args,{windowsHide:true})
  let output='',local=''
  proc.stdout.setEncoding('utf8').on('data',s=>output+=s)
  proc.stderr.setEncoding('utf8').on('data',s=>local+=s)
  proc.on('error',reject)
  proc.on('close',code=>code===0?resolve({output,local}):reject(new Error('CTP rejected this operation')))
  proc.stdin.on('error',reject)
  proc.stdin.end(text)
 })
}
const esc=(s:string)=>s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;')
let proxy:ChildProcess|undefined
export function activate(ctx:vscode.ExtensionContext){
 const bar=vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Right,60)
 bar.text='CTP';bar.command='ctp.diff';bar.show()
 ctx.subscriptions.push(bar,{dispose:()=>proxy?.kill()})
 const refs=new Map<string,string>()
 const register=(id:string,fn:()=>unknown)=>ctx.subscriptions.push(vscode.commands.registerCommand('ctp.'+id,async()=>{
  try{await fn()}catch{vscode.window.showErrorMessage('CTP could not complete the command. Check the executable and local session.')}
 }))
 async function processText(id:string){
  const editor=vscode.window.activeTextEditor
  if(!editor)return
  const text=editor.selection.isEmpty?editor.document.getText():editor.document.getText(editor.selection)
  if(id==='unpack'){
   const ref=text.match(/@ref:([a-f0-9]{8})/)?.[1]
   if(!ref||!refs.has(ref))throw new Error()
   const {output}=await run(['unpack','--session',refs.get(ref)!,'--reference',ref],'')
   return vscode.window.showTextDocument(await vscode.workspace.openTextDocument({content:output}),vscode.ViewColumn.Beside)
  }
  const {output,local}=await run([id==='copy'||id==='diff'?'pipe':id,'--json','--exact'],text)
  const env:Envelope=JSON.parse(output)
  const {session,exact}=JSON.parse(local)
  for(const p of env.pointers??[])refs.set(p.id,session)
  const [a,b]=exact.cl100k
  bar.text=`CTP: ${a?Math.round(100*(b-a)/a):0}% | ${env.stats.masked_count} masked`
  if(id==='copy'){await vscode.env.clipboard.writeText(env.payload);return}
  const w=vscode.window.createWebviewPanel('ctp.preview','CTP local preview',vscode.ViewColumn.Beside,{enableScripts:false,localResourceRoots:[]})
  w.webview.html=`<!DOCTYPE html><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'"><style>main{display:grid;grid-template-columns:1fr 1fr;gap:1rem}pre,code{white-space:pre-wrap;overflow-wrap:anywhere}section{min-width:0;padding:1em;border:1px solid var(--vscode-panel-border)}</style><h2>${env.stats.masked_count} masked</h2><p>cl100k ${a} → ${b} · o200k ${exact.o200k.join(' → ')}</p><main><section>Original<pre>${esc(text)}</pre></section><section>${env.mode}<pre>${esc(env.payload)}</pre></section></main><p>Output SHA256</p><code>${esc(String(env.receipt.hash_out))}</code>`
 }
 for(const name of ['pack','shield','copy','diff','unpack'])register(name,()=>processText(name))
 register('start',()=>{
  if(proxy)return
  proxy=spawn(exe(),['proxy'],{stdio:'ignore',windowsHide:true})
  proxy.on('error',()=>vscode.window.showErrorMessage('Could not start CTP.'))
  proxy.on('close',()=>{proxy=undefined;bar.tooltip='Proxy stopped'})
  bar.tooltip='Proxy on 127.0.0.1:7700'
 })
 register('stop',()=>proxy?.kill())
}
