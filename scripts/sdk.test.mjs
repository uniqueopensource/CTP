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
