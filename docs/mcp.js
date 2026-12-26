'use strict'
const el=id=>document.getElementById(id)
const config={command:'npx',args:['-y','@uniqueoss/ctp@0.1.0','mcp']}
const formatted=value=>JSON.stringify(value,null,2)
const generic=formatted({mcpServers:{ctp:config}})
const examples={
  codex:['Run in your terminal. Review the command and restart Codex.','codex mcp add ctp -- npx -y @uniqueoss/ctp@0.1.0 mcp'],
  claude:['Run in your terminal. Approve the local server in Claude Code.','claude mcp add --transport stdio ctp -- npx -y @uniqueoss/ctp@0.1.0 mcp'],
  copilot:['Add the UniqueOSS catalog and install the CTP plugin in Copilot CLI.','copilot plugin marketplace add uniqueopensource/CTP\ncopilot plugin install ctp@uniqueoss-ctp'],
  vscode:['Run MCP: Open User Configuration and merge this entry into the servers object. Do not overwrite your other servers.',formatted({servers:{ctp:{type:'stdio',...config}}}),'mcp.json'],
  cursor:['Open the link or merge this entry into .cursor/mcp.json. Review the command before enabling it.',generic,'mcp.json'],
  gemini:['Install the public Gemini CLI extension from the main branch. Review its permissions, then restart Gemini CLI.','gemini extensions install https://github.com/uniqueopensource/CTP --ref=main'],
  desktop:['Choose the desktop bundle on this page or merge this entry into claude_desktop_config.json. Restart the app.',generic,'claude_desktop_config.json'],
  cline:['Open Cline MCP Servers and edit your MCP settings. Merge this entry alongside existing servers.',generic,'cline_mcp_settings.json'],
  generic:['Merge this entry into a client that supports local standard input and output. Keep your other entries.',generic,'ctp.json'],
  docker:['Use this command in your local MCP client. Keep standard input open and omit a terminal allocation.','docker run --rm -i uniqueoss/ctp:0.1.0 mcp',null,'Requires Docker. Stopping the container clears its temporary state.'],
  native:['Set the MCP command to the absolute path of your trusted CTP executable. Pass mcp as its only argument.','ctp mcp',null,'The server waits for MCP messages over standard input. No network listener is needed.']
}
function update(){
 const id=el('client').value
 const [help,code,file,note]=examples[id]
 el('instruction').textContent=help
 el('config').textContent=code
 el('dependency').textContent=note||'The npm command requires Node.js 20 or newer and downloads CTP on first use. Windows users can use an installed ctp.exe with mcp as its argument.'
 el('copy').textContent=file?'Copy config':'Copy command'
 el('deep').hidden=id!=='cursor'
 el('deep').href='cursor://anysphere.cursor-deeplink/mcp/install?name=ctp&config='+encodeURIComponent(btoa(JSON.stringify(config)))
 el('file').hidden=!file
 if(file){ el('file').href='data:application/json;charset=utf-8,'+encodeURIComponent(code+'\n');el('file').download=file }
}
const initial=new URLSearchParams(location.search).get('client')
if(Object.hasOwn(examples,initial))el('client').value=initial
el('client').onchange=update
update()
el('copy').onclick=async()=>{
 try{await navigator.clipboard.writeText(el('config').textContent);el('copy').textContent='Copied'}
 catch{getSelection().selectAllChildren(el('config'));el('copy').textContent='Selected for copying'}
}
const platform=el('platform')
const download=el('build')
const statusLine=el('status')
function createDownload(data,name){
 const link=document.createElement('a')
 link.href=URL.createObjectURL(new Blob([data],{type:'application/octet-stream'}))
 link.download=name
 document.body.appendChild(link)
 link.click()
 link.remove()
 setTimeout(()=>URL.revokeObjectURL(link.href),60000)
}
download.onclick=()=>{
 const selected=platform.value
 download.disabled=platform.disabled=true
 statusLine.textContent='Fetching the pinned npm release…'
 let worker
 const finish=message=>{
   if(worker)worker.terminate()
   statusLine.textContent=message
   download.disabled=platform.disabled=false
 }
 const fail=()=>finish('Could not verify the bundle. Try again or use the CLI setup.')
 try{
   worker=new Worker('bundle.js')
   worker.onerror=fail
   worker.onmessage=({data})=>{
      if(data.status){statusLine.textContent=data.status;return}
      if(data.error||!data.output)return fail()
      const name='ctp-0.1.0-'+selected+'.mcpb'
      createDownload(data.output,name)
      finish('Verified '+name+'. Check your downloads.')
   }
   worker.postMessage(selected)
 }catch{fail()}
}
