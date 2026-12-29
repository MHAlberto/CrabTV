export {}
const el=(s:string)=>document.querySelector<HTMLElement>(s)!
const tv=location.pathname==='/tv'
const dialog=document.querySelector('dialog')!
const pair=el('#pair'),controls=el('#controls'),pad=el('#pad')
const state=el('#state'),status=el('output')
let socket:WebSocket|undefined,ready=false,auto=false,drag=false,expires=0,mock=false
let timer=0,retry=0,delay=500
document.body.classList.toggle('big',tv)
el(tv?'#tv':'#phone').hidden=false
function notice(s:string){
 status.textContent=s
 clearTimeout(timer)
 timer=window.setTimeout(()=>status.textContent='',4000)
}
function send(data:object|string){
 if(!ready||socket?.readyState!==1)return notice('Sin conexión')
 socket.send(typeof data==='string'?data:JSON.stringify(data))
}
function connect(code?:string){
 clearTimeout(retry)
 const token=sessionStorage.getItem('remote')
 if(!tv&&!token&&!code){state.textContent='Sin vincular';return}
 const ws=socket=new WebSocket('ws://'+location.host+'/api/v1/ws')
 ws.onopen=()=>ws.send(JSON.stringify(tv?{op:'tv'}:code?{op:'pair',code}:{op:'resume',token}))
 ws.onclose=()=>{
 if(socket!==ws)return
 ready=false
 setDrag(false)
 state.textContent='Sin conexión'
 retry=window.setTimeout(()=>connect(),delay)
 delay=Math.min(delay*2,8000)
 }
 ws.onmessage=e=>{
 if(socket!==ws)return
 const msg=JSON.parse(e.data)
 if(msg.denied){
 sessionStorage.removeItem('remote')
 controls.hidden=true;pair.hidden=false
 notice('Vinculación inválida o caducada. Solicita otro código.')
 ws.close();return
 }
 if(msg.error)return notice('No se pudo completar la acción. Comprueba la ventana activa y la sesión Xorg.')
 if(msg.apps){
 delay=500;ready=true;mock=msg.mock
 if(!tv){sessionStorage.setItem('remote',msg.token);pair.hidden=true;controls.hidden=false}
 state.textContent=mock?'Simulación':tv?'Servidor activo':'Conectado'
 el('#address').textContent=msg.address||'Sin red privada'
 el('#issue').hidden=!msg.address
 const list=el((tv?'#tv':'#phone')+' .apps')
 list.replaceChildren()
 for(const app of msg.apps){
 const b=document.createElement('button')
 b.textContent=app.name;b.dataset.id=app.id
 b.onclick=()=>send({op:'open',id:app.id})
 list.append(b)
 }
 if(tv)(list.querySelector('button')||el('#settings')).focus()
 send('ping')
 }
 if(typeof msg.auto==='boolean'){
 auto=msg.auto
 el('#auto').textContent='Modo TV · '+(auto?'Activado':'Desactivado')
 }
 if(msg.pin){expires=Date.now()+120000;el('#pin').textContent=msg.pin+' · 2 min · HTTP sin cifrar'}
 if(tv&&typeof msg.paired==='boolean'){
 state.textContent=(mock?'Simulación · ':'')+(msg.paired?'Mando vinculado':'Sin mando vinculado')
 if(!msg.pending)expires=0
 }
 }
}
pair.onsubmit=e=>{e.preventDefault();const field=document.querySelector<HTMLInputElement>('#pair input')!;connect(field.value);field.value=''}
el('#write').onsubmit=e=>{e.preventDefault();const field=document.querySelector<HTMLInputElement>('#write input')!;send({op:'text',text:field.value});field.value=''}
el('#settings').onclick=()=>dialog.showModal()
el('#close').onclick=()=>dialog.close()
el('#issue').onclick=()=>{send('issue')}
el('#revoke').onclick=()=>{send('revoke');expires=0;notice('Vinculación eliminada')}
el('#auto').onclick=()=>send({op:'autostart',on:!auto})
el('#quit').onclick=()=>send({op:'quit'})
el('#home').onclick=()=>{setDrag(false);send({op:'home'})}
document.querySelectorAll('button').forEach(b=>{
 const {page,key,button,volume,power}=b.dataset
 if(page)b.onclick=()=>send({op:'settings',page})
 if(key)b.onclick=()=>send({op:'key',key})
 if(button)b.onclick=()=>send({op:'click',button})
 if(volume)b.onclick=()=>send({op:'volume',mode:volume})
 if(power)b.onclick=()=>{if(confirm('¿'+b.textContent+' el equipo?'))send({op:'power',mode:power})}
})
function setDrag(on:boolean){drag=on;el('#drag').setAttribute('aria-pressed',String(on))}
el('#drag').onclick=()=>{setDrag(!drag);send({op:'click',button:drag?'Down':'Up'})}
let x=0,y=0,dx=0,dy=0,distance=0,pending=false
pad.onpointerdown=e=>{
 pad.setPointerCapture(e.pointerId);x=e.clientX;y=e.clientY;distance=0
}
pad.onpointermove=e=>{
 if(!pad.hasPointerCapture(e.pointerId))return
 const scale=document.querySelector<HTMLInputElement>('[type=range]')!.valueAsNumber
 dx+=(e.clientX-x)*scale;dy+=(e.clientY-y)*scale;distance+=Math.abs(e.clientX-x)+Math.abs(e.clientY-y)
 x=e.clientX;y=e.clientY
 if(!pending){
 pending=true
 setTimeout(()=>{
 if(socket&&socket.bufferedAmount<2048&&ready)send({op:'move',x:Math.round(dx),y:Math.round(dy)})
 dx=dy=0;pending=false
 },34)
 }
}
pad.onpointerup=()=>{if(distance<4&&!drag)send({op:'click',button:'Left'})}
document.addEventListener('keydown',e=>{
 if(!tv||!e.key.startsWith('Arrow'))return
 e.preventDefault()
 const current=document.activeElement as HTMLElement
 const center=(n:HTMLElement)=>{const r=n.getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]}
 const [cx,cy]=center(current)
 const horizontal=['ArrowLeft','ArrowRight'].includes(e.key)
 const sign=['ArrowLeft','ArrowUp'].includes(e.key)?-1:1
 let score=Infinity,best:HTMLElement|undefined
 for(const b of (dialog.open?dialog:el('#tv')).querySelectorAll('button')){
 if(!b.offsetWidth||b===current)continue
 const [a,h]=center(b)
 const forward=(horizontal?a-cx:h-cy)*sign,lateral=Math.abs(horizontal?h-cy:a-cx)
 if(forward>2&&forward+2*lateral<score){score=forward+2*lateral;best=b}
 }
 best?.focus()
})
function tick(){
 el('time').textContent=tv?new Date().toLocaleTimeString('es',{hour:'2-digit',minute:'2-digit'}):''
 if(Date.now()>=expires){el('#pin').textContent=''}
}
tick();setInterval(tick,1000)
setInterval(()=>{if(ready)send('ping')},5000)
window.addEventListener('pageshow',e=>{if(e.persisted)connect()})
connect()

