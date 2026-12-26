import {readFileSync,writeFileSync,readdirSync,copyFileSync,cpSync,mkdirSync} from 'node:fs'
import {execFileSync} from 'node:child_process'
import {resolve} from 'node:path'
import {Resvg} from '@resvg/resvg-js'
import {zipSync} from 'fflate'
const svg=readFileSync('assets/ctp.svg')
const render=value=>new Resvg(svg,{fitTo:{mode:'width',value}}).render().asPng()
const write=(path,data)=>writeFileSync(path,data)
write('dist/vscode/icon.png',render(256))
for(const f of ['LICENSE-APACHE','LICENSE-MIT']){
 for(const dir of ['dist/vscode','dist/wasm'])copyFileSync(f,dir+'/'+f)
}
for(const size of [16,48,128])write('dist/browser/'+size+'.png',render(size))
const bundle=folder=>Object.fromEntries(readdirSync(folder,{withFileTypes:true}).filter(f=>f.isFile()).map(f=>[f.name,readFileSync(folder+'/'+f.name)]))
const files=bundle('dist/browser')
for(const browser of ['chrome','edge','firefox']){
 const manifest=JSON.parse(files['manifest.json'])
 if(browser==='firefox')manifest.browser_specific_settings={gecko:{id:'ctp@uniqueoss.com',strict_min_version:'140.0',data_collection_permissions:{required:['none']}}}
 write('dist/ctp-'+browser+'.zip',zipSync({...files,'manifest.json':Buffer.from(JSON.stringify(manifest))}))
}
write('dist/ctp-playground.zip',zipSync(bundle('dist/web/ctp')))
write('dist/ctp-action.zip',zipSync(bundle('packages/github-action')))
execFileSync(process.execPath,[resolve('node_modules/@vscode/vsce/vsce'),'package','--no-dependencies','--skip-license','--out','../ctp.vsix'],{cwd:'dist/vscode',stdio:'inherit'})
for(const dir of ['packages/npm-cli','dist/wasm']){
 execFileSync('npm',['pack','--pack-destination',resolve('dist'),'--silent'],{cwd:dir,stdio:'inherit'})
}
