import { gunzipSync, strFromU8, strToU8, zipSync } from 'fflate'
const encode = text => strToU8(text)
export const hexHash = async bytes => Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256', bytes)), b=>b.toString(16).padStart(2,'0')).join('')
export async function desktop(platform, bytes, release) {
  const pin = release.packages[platform]
  if (!pin || await hexHash(bytes) !== pin.digest) throw Error('Package checksum mismatch')
  // These exact, pinned npm archives always put the executable first.
  const tar = gunzipSync(bytes)
  const exe = platform==='win32-x64' ? 'ctp.exe' : 'ctp'
  const field = (pos,len) => strFromU8(tar.subarray(pos,pos+len)).split('\0')[0].trim()
  const size = parseInt(field(124,12),8)
  if(field(0,100)!=='package/'+exe || field(156,1)!=='0' ||
     !Number.isSafeInteger(size) || size<1 || size>tar.length-512) throw Error('Unexpected package layout')
  const entry = 'server/'+exe
  const manifest = {
    manifest_version:'0.3',name:'ctp',display_name:'CTP Local Context',
    version:release.version,description:'Mask sensitive values and fold repeated text locally. Expand individual references and verify signed receipts.',
    author:{name:'UniqueOSS',url:'https://uniqueoss.com'},
    homepage:'https://uniqueopensource.github.io/CTP/mcp.html',
    repository:{type:'git',url:'https://github.com/uniqueopensource/CTP'},
    license:'MIT OR Apache-2.0',icon:'icon.png',
    server:{type:'binary',entry_point:entry,mcp_config:{command:'${__dirname}/'+entry,args:['mcp']}},
    compatibility:{platforms:[platform.split('-')[0]]},
    tools:release.tools
  }
  const options=mode=>({os:3,attrs:(mode<<16)>>>0,mtime:new Date(2026,11,26,0,0,0),level:6})
  const data=(text)=>[encode(text),options(0o100644)]
  return zipSync({
    'manifest.json':data(JSON.stringify(manifest,null,2)+'\n'),
    'LICENSE-MIT':data(release.mit),'LICENSE-APACHE':data(release.apache),
    'icon.png':[Uint8Array.from(atob(release.icon),c=>c.charCodeAt(0)),options(0o100644)],
    [entry]:[tar.subarray(512,512+size),options(0o100755)]
  })
}
