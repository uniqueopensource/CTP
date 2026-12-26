import {spawnSync} from 'node:child_process'
import {createRequire} from 'node:module'
export function binary(){
 if(process.env.CTP_BIN)return process.env.CTP_BIN
 return createRequire(import.meta.url).resolve(`@uniqueoss/ctp-${process.platform}-${process.arch}/ctp${process.platform==='win32'?'.exe':''}`)
}
function invoke(args,input=''){
 const r=spawnSync(binary(),args,{input,encoding:'utf8',maxBuffer:128*1024*1024})
 if(r.status!==0) throw new Error('CTP operation failed with code '+r.status)
 return r
}
function transform(mode,input,policy){
 const r=invoke([mode,'--json',...(policy?['--policy',policy]:[])],input)
 const e=JSON.parse(r.stdout)
 // Keep local capability out of serialized payloads, including object spread.
 Object.defineProperty(e,'session',{value:JSON.parse(r.stderr.split('\n')[0]).session})
 return e
}
export const pack=(s,p)=>transform('pack',s,p)
export const shield=(s,p)=>transform('shield',s,p)
export const pipe=(s,p)=>transform('pipe',s,p)
export const unpack=e=>invoke(['unpack','--session',e.session],JSON.stringify(e)).stdout
export const unshield=(s,e)=>invoke(['unshield','--session',e.session],s).stdout
export function verifyReceipt(receipt,publicKey){
 try{return JSON.parse(invoke(['verify','-','--json','--pubkey',publicKey],JSON.stringify(receipt)).stdout).valid===true}catch{return false}
}
