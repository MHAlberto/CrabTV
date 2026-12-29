import { chromium } from 'playwright'
import { spawn } from 'node:child_process'
import assert from 'node:assert/strict'
import { once } from 'node:events'
const server=spawn(process.argv[2]||'target/debug/crabtv',['mock'],{stdio:['ignore','pipe','inherit'],env:{...process.env,HOME:process.cwd()+'/target',XDG_CONFIG_HOME:process.cwd()+'/target/test-config'}})
let browser
try {
 await Promise.race([once(server.stdout,'data'),once(server,'exit').then(()=>{throw Error('Servidor detenido')})])
 browser=await chromium.launch(process.platform==='win32'?{channel:'chrome'}:{})
 const tv=await browser.newPage({viewport:{width:1280,height:720}})
 const mobile=await browser.newPage({viewport:{width:390,height:844}})
 for(const p of [tv,mobile]){
 p.setDefaultTimeout(5500)
 p.on('pageerror',err=>console.error(err))
 }
 await tv.goto('http://127.0.0.1:8080/tv')
 await mobile.goto('http://127.0.0.1:8081/')
 assert.equal(await mobile.evaluate(()=>new Promise(resolve=>{
 const ws=new WebSocket('ws://127.0.0.1:8081/api/v1/ws')
 ws.onopen=()=>ws.send(JSON.stringify({op:'tv'}))
 ws.onmessage=e=>resolve(JSON.parse(e.data).denied)
 })),true)
 await tv.waitForSelector('[data-id=netflix]')
 await tv.keyboard.press('ArrowRight')
 assert.equal(await tv.evaluate(()=>document.activeElement.dataset.id),'max')
 await tv.keyboard.press('ArrowDown')
 assert.equal(await tv.evaluate(()=>document.activeElement.dataset.id),'stremio')
 await tv.screenshot({path:'target/tv.png'})
 await tv.click('#issue')
 await tv.waitForSelector('#pin:not(:empty)')
 const pin=(await tv.textContent('#pin')).slice(0,8)
 await mobile.fill('#pair input',pin)
 await mobile.click('#pair button')
 await mobile.waitForSelector('#controls')
 await mobile.screenshot({path:'target/remote.png'})
 await mobile.reload()
 await mobile.waitForSelector('#controls')
 await mobile.click('[data-key=Up]')
 await tv.click('#settings')
 await tv.click('#revoke')
 await mobile.click('#home')
 await mobile.waitForSelector('#pair')
 console.log('OK: acceso, navegación, vinculación, reconexión y revocación')
} finally {
 server.kill()
 await browser?.close()
}
