import assert from 'node:assert/strict'
import {readFileSync, readdirSync} from 'node:fs'
import {Session, initSync, verifyReceipt} from '../dist/wasm/ctp.js'

const load = path => readFileSync(new URL(path, import.meta.url))
initSync({module:load('../dist/wasm/ctp_bg.wasm')})
const names = readdirSync(new URL('../spec/vectors/', import.meta.url))
  .filter(name=>name.endsWith('.json')).sort()
assert.ok(names.length >= 39)
const failed = []
for (const file of names) {
  const v = JSON.parse(load('../spec/vectors/'+file))
  const ctx = new Session(v.policy ?? '', 1)
  try {
    const run = () => ctx.transform(v.input, v.mode, 1)
    if (v.block) {
      assert.throws(run, /CTP operation rejected/)
      continue
    }
    const wire = run()
    const view = JSON.parse(wire)
    assert.equal(ctx.unpack(wire, 1), v.input)
    assert.ok(!Object.hasOwn(view, 'vault_ref'))
    if (v.expected !== undefined) assert.equal(view.payload, v.expected)
    if (v.contains !== undefined) assert.ok(view.payload.includes(v.contains))
    if (v.hash_in) assert.equal(view.receipt.hash_in, v.hash_in)
    if (v.digest) assert.equal(view.pointers[0].digest, v.digest)
    if (v.split) assert.equal(ctx.unshield(view.payload, 1), v.input)
    if (v.public_key) {
      assert.equal(verifyReceipt(JSON.stringify(v.signed_receipt), v.public_key), v.valid)
    }
  } catch {
    failed.push(file)
  } finally {
    ctx.free()
  }
}
assert.deepEqual(failed, [], 'Wasm vector failures in '+failed.join(', '))
console.log('PASS', names.length, 'Wasm vectors with whole message restoration')
