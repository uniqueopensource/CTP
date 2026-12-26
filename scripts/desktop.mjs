// Build repeatable native desktop bundles from the released npm archives.
import { readFileSync,writeFileSync,mkdirSync } from 'node:fs'
import { resolve } from 'node:path'
import { build } from 'esbuild'
import { desktop,hexHash } from '../packages/mcp/bundle.mjs'
const dest='dist/desktop'
mkdirSync(dest,{recursive:true})
const source=process.argv[2]
const read=path=>readFileSync(path,'utf8')
const digests=Object.fromEntries(read('reports/SHA256SUMS').trim().split('\n').map(line=>line.split(/\s+/).reverse()))
const version='0.1.0'
const release={version,packages:{},icon:readFileSync('docs/ctp.png').toString('base64'),
 mit:read('LICENSE-MIT'),apache:read('LICENSE-APACHE'),
 tools:Object.entries({
   ctp_shield:'Mask recognized sensitive text.',
   ctp_pack:'Mask text and fold repeated sections.',
   ctp_expand:'Retrieve a masked block in the current process.',
   ctp_verify_receipt:'Check a signed receipt against a trusted public key.',
   ctp_stats:'Show aggregate local usage counts.',
   ctp_unshield:'Restore placeholders only on an explicitly enabled, trusted local server. Disabled in this bundle.'
 }).map(([name,description])=>({name,description}))}
const sums=[]
for (const p of ['darwin-arm64','darwin-x64','win32-x64','linux-arm64','linux-x64']) {
  const archive='uniqueoss-ctp-'+p+'-'+version+'.tgz'
  const url='https://registry.npmjs.org/@uniqueoss/ctp-'+p+'/-/ctp-'+p+'-'+version+'.tgz'
  const raw=source?readFileSync(resolve(source,archive)):new Uint8Array(await (await fetch(url,{redirect:'error'})).arrayBuffer())
  const target=release.packages[p]={url,digest:digests[archive]}
  const bundle=await desktop(p,raw,release)
  const name='ctp-'+version+'-'+p+'.mcpb'
  target.bundle=await hexHash(bundle)
  writeFileSync(dest+'/'+name,bundle)
  sums.push(target.bundle+'  '+name)
  console.log('PASS',p,'native tarball verified and MCPB built')
}
writeFileSync('docs/desktop.json',JSON.stringify(release,null,2)+'\n')
writeFileSync('docs/MCPB-SHA256SUMS',sums.join('\n')+'\n')
await build({entryPoints:['packages/mcp/worker.mjs'],outfile:'docs/bundle.js',platform:'browser',bundle:true,minify:true,
  banner:{js:'/* Includes fflate 0.8.2. '+read('node_modules/fflate/LICENSE')+' */'}})
