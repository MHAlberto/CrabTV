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
 async function openChannel(page){
 await page.evaluate(()=>{
   const ws=new WebSocket('ws://127.0.0.1:8080/api/v1/ws')
   window.command=payload=>new Promise((resolve,reject)=>{
     ws.onmessage=e=>resolve(JSON.parse(e.data))
     ws.onerror=()=>reject(Error('WebSocket'))
     if(ws.readyState===1)ws.send(typeof payload==='string'?payload:JSON.stringify(payload))
     else ws.onopen=()=>ws.send(typeof payload==='string'?payload:JSON.stringify(payload))
   })
   return window.command({op:'tv'}).then(msg=>{
     if(msg.mock!==false)throw Error('Se requiere controlador real')
   })
 })
 }
 await openChannel(page)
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
 const second=await browser.newPage()
 await second.goto('http://127.0.0.1:8080/health')
 await openChannel(second)
 const mask=()=>Number(execFileSync('/usr/bin/python3',['-c','from Xlib.display import Display; print(Display().screen().root.query_pointer().mask)'])) & 256
 await second.evaluate(()=>window.command({op:'click',button:'Down'}))
 assert.equal(mask(),256)
 await second.close()
 for(let n=0;n<20&&mask();n++)await sleep(100)
 assert.equal(mask(),0)
 const other=await browser.newPage()
 await other.goto('http://127.0.0.1:8080/health')
 await openChannel(other)
 const slow=page.evaluate(()=>window.command({op:'volume',mode:'Up'})).catch(error=>({failure:error.message}))
 await sleep(300)
 assert.ok((await other.evaluate(()=>window.command('ping'))).items)
 assert.equal((await other.evaluate(()=>window.command({op:'key',key:'Up'}))).busy,true)
 const result=await slow
 assert.equal(result.error,true,JSON.stringify(result))
 await other.close()
 // Only terminate the dedicated launcher child in this isolated fixture.
 const parent=execFileSync('ps',['-p',launcher,'-o','ppid='],{encoding:'utf8'}).trim()
 assert.equal(parent,process.env.SERVER_PID)
 process.kill(Number(launcher),'SIGKILL')
 let replacement
 for(let n=0;n<160;n++){
   await sleep(100)
   try{
     const pid=active()
     if(pid&&pid!==launcher&&execFileSync('xdotool',['getactivewindow','getwindowname'],{encoding:'utf8'}).includes('CrabTV')){
       replacement=pid;break
     }
   }catch{}
 }
 assert.ok(replacement,'No se recuperó el lanzador')
 await command({op:'quit'})
 console.log('X11: desconexión durante arrastre, timeout, recuperación y cierre voluntario')
 console.log('X11: teclado, ratón, ventana de prueba y retorno al lanzador')
}finally{await browser.close()}
