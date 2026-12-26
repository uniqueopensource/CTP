chrome.storage.local.get(['saved','masked']).then(v=>{
 for(const key of ['saved','masked'])document.getElementById(key)!.textContent=(v[key]??0).toLocaleString()
})
