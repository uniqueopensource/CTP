import {desktop,hexHash} from './bundle.mjs'
self.onmessage=async({data:platform})=>{
  try {
    const meta=await fetch('./desktop.json',{credentials:'omit',redirect:'error'})
    if(!meta.ok)throw Error()
    const release=await meta.json()
    if(!Object.hasOwn(release.packages,platform))throw Error()
    const url=release.packages[platform].url
    if(new URL(url).origin!=="https://registry.npmjs.org")throw Error()
    const res=await fetch(url,{credentials:'omit',redirect:'error',referrerPolicy:'no-referrer'})
    if(!res.ok)throw Error()
    const bytes=new Uint8Array(await res.arrayBuffer())
    postMessage({status:'Checking the release and preparing your bundle…'})
    const output=await desktop(platform,bytes,release)
    if(await hexHash(output)!==release.packages[platform].bundle)throw Error()
    postMessage({output},[output.buffer])
  } catch { postMessage({error:true}) }
}
