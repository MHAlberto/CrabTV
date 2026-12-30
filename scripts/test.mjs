import jsQR from 'jsqr'
import {PNG} from 'pngjs'
import { chromium } from 'playwright'
import { spawn } from 'node:child_process'
import assert from 'node:assert/strict'
import { once } from 'node:events'
import {createServer} from 'node:net'
const blocker=createServer()
blocker.listen(8081,'127.0.0.1')
await once(blocker,'listening')
async function visibleQR(tv,address){
 const rect=await tv.locator('#qr').boundingBox()
 assert.ok(rect&&rect.y>=0&&rect.y+rect.height<=tv.viewportSize().height)
 const png=PNG.sync.read(await tv.locator('#qr').screenshot())
 assert.equal(jsQR(new Uint8ClampedArray(png.data),png.width,png.height)?.data,address)
}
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
 await tv.getByText(/8081 ocupado/).waitFor()
 await tv.keyboard.press('ArrowRight')
 assert.equal(await tv.evaluate(()=>document.activeElement.dataset.id),'max')
 await tv.keyboard.press('ArrowLeft')
 blocker.close()
 await tv.waitForSelector('#qr')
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
   await visibleQR(tv,'http://127.0.0.1:8081')
   assert.ok(await tv.evaluate(()=>document.documentElement.scrollHeight<=innerHeight))
 }
 await tv.locator('[data-id=netflix]').focus()
 for(const key of ['Right','Right','Right','Down','Left','Left','Left'])await tv.keyboard.press('Arrow'+key)
 assert.equal(await tv.evaluate(()=>document.activeElement.dataset.id),'stremio')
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
 await tv.click('#manage')
 await tv.screenshot({path:'target/catalog.png'})
 await tv.click('[data-choice="apple-toggle"]')
 await tv.waitForSelector('[data-id=apple]')
 await tv.fill('#add input:first-child','Canal local')
 await tv.fill('#add input[type=url]','https://example.org/ver')
 await tv.click('#add button')
 await tv.waitForSelector('[data-id^="user-"]')
 await tv.click('[data-choice$="-remove"]')
 await tv.locator('[data-id^="user-"]').waitFor({state:'detached'})
 await tv.click('#back')
 await tv.click('#manage')
 for(const id of ['plex','crunchyroll','paramount','pluto','twitch']){
   await tv.click('[data-choice="'+id+'-toggle"]')
   await tv.waitForSelector('[data-id="'+id+'"]')
 }
 await tv.click('#back')
 await tv.click('#close')
 for(const height of [720,1080,2160]){
   await tv.setViewportSize({width:height*16/9,height})
   await tv.locator('[data-id=netflix]').focus()
   for(const key of ['Right','Right','Right','Right','Down','Left','Left','Left','Left','Down','Right','Right']){
     await tv.keyboard.press('Arrow'+key)
   }
   assert.equal(await tv.evaluate(()=>document.activeElement.dataset.id),'plex')
   await visibleQR(tv,'http://127.0.0.1:8081')
   assert.ok(await tv.evaluate(()=>document.documentElement.scrollHeight<=innerHeight))
 }
 await tv.setViewportSize({width:1280,height:720})
 await tv.screenshot({path:'target/catalog-13.png'})
 await tv.reload()
 await tv.waitForSelector('[data-id=plex]:focus')
 await tv.click('#settings')
 await tv.click('#update')
 await tv.getByText('Simulación. No se instalan paquetes.').waitFor()
 await tv.click('#revoke')
 await mobile.click('#home')
 await mobile.waitForSelector('#pair')
 const probe=await browser.newPage({viewport:{width:1280,height:720}})
 probe.setDefaultTimeout(5000)
 let channel
 await probe.routeWebSocket('**/api/v1/ws',ws=>{
   channel=ws
   ws.onMessage(raw=>{
     if(raw.includes('"tv"'))ws.send(JSON.stringify({apps:[{id:'netflix',name:'Netflix'}],address:'',mock:true}))
   })
 })
 await probe.goto('http://127.0.0.1:8080/tv')
 await probe.waitForSelector('[data-id=netflix]')
 await probe.waitForSelector('#boot',{state:'hidden'})
 assert.equal(await probe.isVisible('#qr'),false)
 for(const address of ['http://192.168.1.20:8081','http://10.0.0.2:8081']){
   channel.send(JSON.stringify({address,paired:false}))
   await probe.waitForSelector('#qr')
   await visibleQR(probe,address)
 }
 channel.send(JSON.stringify({address:'',paired:false}))
 await probe.waitForSelector('#qr',{state:'hidden'})
 channel.send(JSON.stringify({items:[],address:'http://10.0.0.2:8081'}))
 await probe.waitForSelector('#issue:focus')
 channel.send(JSON.stringify({items:[{id:'long',name:'A'.repeat(64)}]}))
 await probe.waitForSelector('[data-id=long]')
 await probe.locator('[data-id=long]').focus()
 assert.ok(await probe.evaluate(()=>document.documentElement.scrollWidth<=innerWidth))
 await probe.close()
 console.log('OK: acceso, navegación, vinculación, reconexión y revocación')
} finally {
 if(blocker.listening)blocker.close()
 server.kill()
 await browser?.close()
}
