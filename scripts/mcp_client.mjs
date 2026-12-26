// Run in an isolated directory with @modelcontextprotocol/sdk installed.
import { Client } from '@modelcontextprotocol/sdk/client/index.js'
import { StdioClientTransport } from '@modelcontextprotocol/sdk/client/stdio.js'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { fileURLToPath } from "node:url"
import { join, resolve } from 'node:path'
import assert from 'node:assert/strict'

const example = JSON.parse(readFileSync('spec/vectors/36_signature.json'))
const home = mkdtempSync(join(tmpdir(), 'ctp-mcp-'))
const config = JSON.parse(readFileSync('gemini-extension.json')).mcpServers.ctp
const launch = process.argv[2] ? {command:resolve(process.argv[2]), args:['mcp']} : config
const client = new Client({ name:'ctp-local-check', version:'0.1.0' })
const transport = new StdioClientTransport({
  ...launch, env:{PATH:process.env.PATH, HOME:process.env.HOME, CTP_HOME:home},
  cwd:fileURLToPath(new URL('.',import.meta.url)), stderr:'pipe'
})
try {
  await client.connect(transport)
  const tools = (await client.listTools()).tools.map(t=>t.name).sort()
  assert.deepEqual(tools, ['ctp_expand','ctp_pack','ctp_shield','ctp_stats','ctp_unshield','ctp_verify_receipt'])
  console.log('PASS MCP client connected and discovered all six tools')
  async function run(name, args, error=false) {
    const r=await client.callTool({name,arguments:args})
    assert.equal(!!r.isError,error,name)
    return r.content[0].text
  }
  const sample='sample@example.test'
  const clean=await run('ctp_shield',{text:sample+' '+sample})
  assert.equal(clean,'[[EMAIL_1]] [[EMAIL_1]]')
  assert.ok(!(await run('ctp_unshield',{text:clean},true)).includes(sample))
  const input=('INFO '+sample+' arrived\n').repeat(60)+'ERROR task paused\n'
  const view=await run('ctp_pack',{text:input})
  assert.ok(!view.includes(sample) && view.includes('ERROR task paused'))
  const id=view.match(/@ref:[a-f0-9]{8}/)[0]
  assert.equal(await run('ctp_expand',{id}),('INFO [[EMAIL_1]] arrived\n').repeat(60))
  assert.equal(typeof JSON.parse(await run('ctp_stats',{})),'object')
  console.log('PASS masking, default restoration denial, scoped expansion and stats')
  const proof={pubkey:example.public_key,receipt:JSON.stringify(example.signed_receipt)}
  assert.equal(await run('ctp_verify_receipt',proof),'verified')
  example.signed_receipt.masked_count+=1
  await run('ctp_verify_receipt',{...proof,receipt:JSON.stringify(example.signed_receipt)},true)
  console.log('PASS MCP accepted the valid receipt and rejected the changed count')
} finally {
  await client.close()
  rmSync(home,{recursive:true,force:true})
}
