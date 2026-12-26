import {test} from 'node:test'
import assert from 'node:assert/strict'
import {mkdtempSync,writeFileSync,rmSync,readFileSync} from 'node:fs'
import {tmpdir} from 'node:os'
import {resolve,join} from 'node:path'
import {spawnSync} from 'node:child_process'
import * as sdk from '../packages/npm-cli/index.mjs'
const tmp=mkdtempSync(join(tmpdir(),'ctp-'))
process.env.CTP_HOME=join(tmp,'private')
process.env.CTP_BIN??=resolve('target/release/ctp'+(process.platform==='win32'?'.exe':''))
test('native SDK binds local sessions and excludes them on the wire',()=>{
 const text='test@example.test 😀'
 const a=sdk.shield(text),b=sdk.pack('INFO test\n'.repeat(200)),c=sdk.pipe(text)
 assert(!JSON.stringify(a).includes(a.session))
 assert.equal(sdk.unshield(a.payload,a),text)
 assert.equal(sdk.unpack(b),'INFO test\n'.repeat(200))
 assert.equal(sdk.unpack(c),text)
 const init=spawnSync(sdk.binary(),['init','--json'],{cwd:tmp,encoding:'utf8'})
 const key=JSON.parse(init.stdout).public_key
 const signed=sdk.pipe(text,join(tmp,'ctp.toml'))
 assert(sdk.verifyReceipt(signed.receipt,key))
 assert(!sdk.verifyReceipt({...signed.receipt,masked_count:4},key))
})
test('action blocks synthetic email and keeps summary private',()=>{
 const action=resolve('packages/github-action/index.cjs')
 writeFileSync(join(tmp,'test.txt'),'test@example.test')
 const result=spawnSync(process.execPath,[action],{cwd:tmp,env:{...process.env,INPUT_MODE:'scan',INPUT_BINARY:sdk.binary(),INPUT_PATH:'test.txt',GITHUB_STEP_SUMMARY:join(tmp,'summary')}})
 assert.equal(result.status,2);assert(!readFileSync(join(tmp,'summary'),'utf8').includes('@'))
})
process.on('exit',()=>rmSync(tmp,{recursive:true,force:true}))

test('editor command handlers with a simulated VS Code window and actual CLI',async()=>{
 const {createRequire}=await import('node:module')
 const require=createRequire(import.meta.url)
 const handlers={},bar={show(){}},view={}
 let text='INFO ready\n'.repeat(48)+'ERROR user test@example.test',copied='',expanded=''
 const editor={
   commands:{registerCommand:(name,fn)=>{handlers[name]=fn}},
   env:{clipboard:{writeText:s=>{copied=s}}},
   workspace:{getConfiguration:()=>({get:()=>sdk.binary()}),openTextDocument:({content})=>content},
   StatusBarAlignment:{Right:1},ViewColumn:{Beside:2},
   window:{createStatusBarItem:()=>bar,activeTextEditor:{selection:{isEmpty:true},document:{getText:()=>text}},
     createWebviewPanel:()=>({webview:view}),showTextDocument:s=>{expanded=s},showErrorMessage:s=>assert.fail(s)}
 }
 const mod={exports:{}}
 const code=readFileSync('dist/vscode/extension.cjs','utf8')
 new Function('module','require',code)(mod,name=>name==='vscode'?editor:require(name))
 mod.exports.activate({subscriptions:[]})
 assert.equal(Object.keys(handlers).length,7)
 await handlers['ctp.copy']()
 assert.match(copied,/\[\[EMAIL_1\]\]/);assert(!copied.includes('@example.test'))
 text=copied.match(/@ref:[0-9a-f]{8}/)[0]
 await handlers['ctp.unpack']()
 assert.equal(expanded,'INFO ready\n'.repeat(48))
 text='test@example.test'
 await handlers['ctp.diff']()
 assert.match(bar.text,/1 masked/);assert.match(view.html,/cl100k/);assert.match(view.html,/Output SHA256/)
})
