import {Session,initSync} from '../dist/wasm/ctp.js'
import bytes from '../dist/wasm/ctp_bg.wasm'
import type {Envelope} from './npm-cli/index'
initSync({module:bytes})
export const now=()=>Math.floor(Date.now()/1000)
export const session=()=>new Session('',now())
export function mark(node:HTMLElement,s:string){
 node.replaceChildren()
 for(const part of s.split(/(\[\[[A-Z0-9_]+_\d+\]\]|@ref:[0-9a-f]{8})/g)){
  if(part.startsWith('[[')||part.startsWith('@ref:')){
   const el=document.createElement('mark');el.textContent=part;node.append(el)
  }else node.append(document.createTextNode(part))
 }
}
export function transform(ctx:Session,s:string,mode:string):Envelope{
 return JSON.parse(ctx.transform(s,mode,now()))
}
