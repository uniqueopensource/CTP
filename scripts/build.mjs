import {build} from 'esbuild'
import {mkdirSync,copyFileSync,writeFileSync,readFileSync} from 'node:fs'
for (const path of ['web/ctp','browser','vscode','wasm'])mkdirSync('dist/'+path,{recursive:true})
const bundle=(input,output,options={})=>build({entryPoints:['packages/'+input],outfile:'dist/'+output,platform:'browser',target:'es2022',bundle:true,format:'iife',loader:{'.wasm':'binary'},define:{'import.meta.url':'""'},...options})
await bundle('web-playground/app.ts','web/ctp/app.js')
await bundle('browser-extension/content.ts','browser/content.js')
await bundle('browser-extension/popup.ts','browser/popup.js')
await bundle('vscode-ctp/extension.ts','vscode/extension.cjs',{platform:'node',format:'cjs',external:['vscode']})
for(const [from,to,files] of [['web-playground','web/ctp',['index.html','style.css']],['browser-extension','browser',['popup.html','manifest.json']],['vscode-ctp','vscode',['package.json','README.md']]]){
 for(const f of files)copyFileSync('packages/'+from+'/'+f,'dist/'+to+'/'+f)
}
copyFileSync('spec/CTP-1.0.md','dist/web/ctp/CTP-1.0.md')
writeFileSync('dist/wasm/package.json',JSON.stringify({name:'@uniqueoss/ctp-wasm',version:'0.1.0',license:'MIT OR Apache-2.0',type:'module',main:'ctp.js',types:'ctp.d.ts',repository:'github:uniqueopensource/CTP'}))
