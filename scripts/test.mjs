import jsQR from 'jsqr'
import {PNG} from 'pngjs'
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
 await tv.waitForSelector('#boot',{state:'hidden'})
 assert.equal(await tv.locator('[data-id] img').count(),7)
 await tv.keyboard.press('ArrowRight')
 assert.equal(await tv.evaluate(()=>document.activeElement.dataset.id),'max')
 await tv.keyboard.press('ArrowDown')
 assert.equal(await tv.evaluate(()=>document.activeElement.dataset.id),'youtube')
 for(const [width,height] of [[3840,2160],[1920,1080],[1280,720]]){
   await tv.setViewportSize({width,height})
   assert.ok(await tv.evaluate(()=>document.documentElement.scrollHeight<=innerHeight))
 }
 await tv.screenshot({path:'target/tv.png'})
 await tv.click('#issue')
 await tv.waitForSelector('#code:not(:empty)')
 const png=PNG.sync.read(await tv.locator('#large').screenshot())
 assert.equal(jsQR(new Uint8ClampedArray(png.data),png.width,png.height)?.data,'http://127.0.0.1:8081')
 await tv.screenshot({path:'target/qr.png'})
 const pin=(await tv.textContent('#code')).slice(0,8)
 await mobile.fill('#pair input',pin)
 await mobile.click('#pair button')
 await mobile.waitForSelector('#controls')
 await mobile.screenshot({path:'target/remote.png'})
 await mobile.reload()
 await mobile.waitForSelector('#controls')
 await mobile.click('[data-key=Up]')
 await mobile.click('#touch')
 await mobile.click('#pad')
 await mobile.click('#keyboard')
 await mobile.fill('#entry input','¡Hola!')
 await mobile.click('#write button')
 await tv.waitForSelector('#link',{state:'hidden',timeout:8000})
 await tv.click('#settings')
 tv.on('dialog',d=>d.accept())
 await tv.click('#auto')
 await tv.getByText('Desactivar modo TV',{exact:true}).waitFor()
 await tv.click('#auto')
 await tv.getByText('Activar modo TV',{exact:true}).waitFor()
 await tv.click('#revoke')
 await mobile.click('#home')
 await mobile.waitForSelector('#pair')
 console.log('OK: acceso, navegación, vinculación, reconexión y revocación')
} finally {
 server.kill()
 await browser?.close()
}
