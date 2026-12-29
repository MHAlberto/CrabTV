// Execute only in the disposable Xvfb session created by the Ubuntu job.
import { chromium } from 'playwright'
import { execFileSync } from 'node:child_process'
import assert from 'node:assert/strict'
import { setTimeout as sleep } from 'node:timers/promises'

assert.equal(process.env.GITHUB_ACTIONS,'true')
function active(){
 try{return execFileSync('xdotool',['getactivewindow','getwindowpid'],{encoding:'utf8'}).trim()}
 catch{return null}
}
const browser=await chromium.launch()
try {
 const page=await browser.newPage()
 await page.goto('http://127.0.0.1:8080/health')
 await page.evaluate(()=>{
   const ws=new WebSocket('ws://127.0.0.1:8080/api/v1/ws')
   window.command=payload=>new Promise((resolve,reject)=>{
     ws.onmessage=e=>resolve(JSON.parse(e.data))
     ws.onerror=()=>reject(Error('WebSocket'))
     if(ws.readyState===1)ws.send(JSON.stringify(payload))
     else ws.onopen=()=>ws.send(JSON.stringify(payload))
   })
   return window.command({op:'tv'}).then(msg=>{
     if(msg.mock!==false)throw Error('Se requiere controlador real')
   })
 })
 async function command(data){
   const reply=await page.evaluate(msg=>window.command(msg),data)
   assert.equal(reply.ok,true,JSON.stringify(data))
 }
 const launcher=active()
 assert.ok(launcher)
 await command({op:'key',key:'Right'})
 await command({op:'move',x:10,y:10})
 await command({op:'open',id:'test'})
 for(let i=0;i<50 && (!active()||active()===launcher);i++)await sleep(100)
 assert.ok(active())
 assert.notEqual(active(),launcher)
 await sleep(500)
 await command({op:'key',key:'Escape'})
 await command({op:'home'})
 await sleep(500)
 assert.equal(active(),launcher)
 console.log('X11: teclado, ratón, ventana de prueba y retorno al lanzador')
}finally{await browser.close()}
