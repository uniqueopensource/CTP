const fs=require('node:fs'),path=require('node:path'),os=require('node:os')
const {execFileSync}=require('node:child_process')
const get=k=>process.env['INPUT_'+k.toUpperCase()]||''
const mode=get('mode')||'scan'
const run=(p,args,input)=>execFileSync(p,args,{input,encoding:'utf8',stdio:['pipe','pipe','pipe'],windowsHide:true,maxBuffer:128*1024*1024})
async function main(){
 if(!['scan','pack','shield','bench','verify-receipt'].includes(mode))throw Error()
 const home=fs.mkdtempSync(path.join(process.env.RUNNER_TEMP||os.tmpdir(),'ctp-action-'))
 process.env.CTP_HOME=home
 const bin=get('binary')
 const ctp=(args,input)=>bin?run(bin,args,input):run('npx',['--yes','--package=@uniqueoss/ctp@0.1.0','--','ctp',...args],input)
 if(mode==='bench'){fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY,ctp(['bench']));return}
 let files=get('path')?[get('path')]:run('git',['ls-files','-z']).split('\0').filter(Boolean)
 if(mode==='verify-receipt'&&!get('path'))files=files.filter(p=>p.endsWith('.ctp.receipt.json'))
 if(!files.length)throw Error()
 let masked=0,saved=0,checked=0
 for(const name of files){
  const file=fs.realpathSync(name)
  if(!file.startsWith(process.cwd()+path.sep)||fs.lstatSync(name).isSymbolicLink())throw Error()
  if(!fs.statSync(file).isFile())continue
  if(mode==='verify-receipt'){
   if(!get('public-key'))throw Error()
   ctp(['verify',file,'--pubkey',path.resolve(get('public-key'))]);checked++;continue
  }
  const x=fs.readFileSync(file)
  if(x.includes(0))continue
  const e=JSON.parse(ctp([mode==='pack'?'pipe':'shield','--no-store','--json','--quiet'],x))
  masked+=e.stats.masked_count;saved+=Math.max(0,e.stats.est_tokens_in-e.stats.est_tokens_out);checked++
  if(mode==='pack'||mode==='shield')fs.writeFileSync(path.join(home,checked+'.ctp.json'),JSON.stringify(e),{mode:0o600})
 }
 if(!checked)throw Error()
 const text=`**CTP** · ${checked} checked · ${saved} estimated tokens saved · ${masked} detections · ${masked?'Review needed':'Passed'}`
 if(process.env.GITHUB_STEP_SUMMARY)fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY,text+'\n')
 if(process.env.GITHUB_OUTPUT)fs.appendFileSync(process.env.GITHUB_OUTPUT,'directory='+home+'\n')
 if(get('comment')==='true'&&process.env.GITHUB_EVENT_NAME==='pull_request'){
  const pr=JSON.parse(fs.readFileSync(process.env.GITHUB_EVENT_PATH)).number
  if(!Number.isInteger(pr)||!get('token'))throw Error()
  const res=await fetch(`https://api.github.com/repos/${process.env.GITHUB_REPOSITORY}/issues/${pr}/comments`,{method:'POST',redirect:'error',headers:{Authorization:'Bearer '+get('token'),'Content-Type':'application/json'},body:JSON.stringify({body:text})})
  if(!res.ok)throw Error()
 }
 if(masked&&get('fail-on-secret')!=='false')process.exitCode=2
}
main().catch(()=>{console.error('CTP check failed. Check trusted binary, files and verification key.');process.exitCode=1})
