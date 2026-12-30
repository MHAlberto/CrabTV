import qrcode from './qr.js'
const el=(s:string)=>document.querySelector<HTMLElement>(s)!
const tv=location.pathname==='/tv'
const dialog=document.querySelector<HTMLDialogElement>('#config')!
const link=document.querySelector<HTMLDialogElement>('#link')!
const issue=el('#issue')
const boot=el('#boot')
const clickSound=new Audio('/assets/tick.wav')
let sound=false
function setSound(on:boolean){
 sound=on
 el('#sound').textContent='Sonidos · '+(on?'Sí':'No')
}
function chime(){
 if(!sound||!tv||!boot.hidden)return
 clickSound.volume=.35
 clickSound.currentTime=0
 void clickSound.play().catch(()=>{})
}
document.addEventListener('click',e=>{if((e.target as HTMLElement).closest('button'))chime()})
el('#sound').onclick=()=>{setSound(!sound);send({op:'sound',on:sound})}
el('#done').onclick=()=>link.close()
link.onclose=()=>{if(expires>0)send('cancel');expires=0}
function drawQR(address:string){
 const qr=qrcode(0,'M')
 qr.addData(address);qr.make()
 const n=qr.getModuleCount()
 for(const id of ['#qr','#large']){
 const canvas=el(id) as HTMLCanvasElement
 const ctx=canvas.getContext('2d')!
 canvas.width=canvas.height=(n+8)*12
 ctx.fillStyle='white';ctx.fillRect(0,0,canvas.width,canvas.height)
 ctx.fillStyle='black'
 for(let i=0;i<n;i++)for(let j=0;j<n;j++)if(qr.isDark(i,j))ctx.fillRect((j+4)*12,(i+4)*12,12,12)
 }
}
let address=''
let network=''
function updateNetwork(next:string,message:string){
 network=message
 if(next===address)return
 address=next
 if(link.open){expires=0;link.close()}
 if(next)drawQR(next)
 if(!next&&document.activeElement===issue)el('#settings').focus()
 issue.hidden=!next
}
function mode(name:string){
 if(drag){send({op:'click',button:'Up'});setDrag(false)}
 el('#wheel').hidden=name!=='keys'
 el('#pointer').hidden=name!=='touch'
 el('#entry').hidden=name!=='keyboard'
 for(const id of ['keys','touch','keyboard'])el('#'+id).setAttribute('aria-pressed',String(name===id))
 if(name==='keyboard')el('#write input').focus()
}
el('#gestures').replaceWith(el('#pointer'),el('#entry'))
for(const id of ['keys','touch','keyboard'])el('#'+id).onclick=()=>mode(id)
el('#hide').onclick=()=>mode('keys')
if(tv){
 boot.hidden=false
 setTimeout(()=>{if(ready)boot.hidden=true},1600)
 setTimeout(()=>boot.hidden=true,5500)
}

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
type App={id:string,name:string,url?:string,hidden?:boolean,cached?:boolean}
const library=document.querySelector<HTMLDialogElement>('#library')!
const feedback=el('#feedback')
let shown=''
function placeholder(b:HTMLElement,app:App){
 const glyph=document.createElement('span')
 glyph.className='glyph'
 glyph.textContent='🌐'
 b.replaceChildren(glyph,document.createTextNode(app.name))
}
function icon(app:App){
 const bundled=['netflix','max','prime','disney','stremio','youtube','vix','apple','paramount','pluto','crunchyroll','twitch','plex']
 if(!bundled.includes(app.id)&&!app.cached)return null
 const img=new Image()
 img.alt=app.name
 img.onerror=()=>{if(img.parentElement)placeholder(img.parentElement,app)}
 img.src=app.cached?'/icon/'+app.id:'/assets/'+app.id+(app.id==='stremio'?'.png':'.jpg')
 return img
}
function render(apps:App[]){
 const key=JSON.stringify(apps)
 if(shown===key)return
 shown=key
 const list=el((tv?'#tv':'#phone')+' .apps')
 const selected=(document.activeElement as HTMLElement)?.dataset.id||sessionStorage.getItem('selection')
 const restoreIssue=document.activeElement===issue
 list.replaceChildren()
 for(const app of apps){
 const b=document.createElement('button')
 b.textContent=app.name;b.dataset.id=app.id
 const img=icon(app)
 if(img)b.replaceChildren(img)
 else placeholder(b,app)
 b.onfocus=()=>{if(tv){el('#hint').textContent=app.name;sessionStorage.setItem('selection',app.id)}}
 b.onclick=()=>send({op:'open',id:app.id})
 list.append(b)
 }
 if(tv){
 list.classList.toggle('compact',apps.length>7)
 list.insertBefore(issue,list.children[13]||null)
 if(!dialog.open&&!link.open){
 const previous=Array.from(list.querySelectorAll('button')).find(b=>b.dataset.id===selected)
 const first=list.querySelector<HTMLButtonElement>('button:not([hidden])')
 const target=restoreIssue&&!issue.hidden?issue:previous||first||el('#settings')
 target.focus()
 }
 }

}
function choices(apps:App[]){
 const box=el('#choices')
 const old=document.activeElement as HTMLElement
 const focus=old.dataset.choice
 box.replaceChildren()
 for(const app of apps){
 const row=document.createElement('div')
 const label=document.createElement('span')
 label.textContent=app.name
 const route=document.createElement('small')
 route.textContent=app.url||''
 label.append(route)
 row.append(label)
 function option(op:string,text:string){
 const b=document.createElement('button')
 b.dataset.choice=app.id+'-'+op
 b.textContent=text
 b.onclick=()=>send({op,id:app.id})
 row.append(b)
 if(focus===b.dataset.choice)requestAnimationFrame(()=>b.focus())
 }
 option('toggle',app.hidden?'Mostrar':'Ocultar')
 if(app.id.startsWith('user-'))option('remove','Quitar')
 else option('earlier','↑')
 box.append(row)
 }
}
el('#manage').onclick=()=>library.showModal()
el('#back').onclick=()=>library.close()
el('#add').onsubmit=e=>{
 e.preventDefault()
 const fields=document.querySelectorAll<HTMLInputElement>('#add input')
 send({op:'add',name:fields[0].value,url:fields[1].value})
}
el('#update').onclick=()=>{
 if(confirm('¿Buscar e instalar la última versión firmada de GitHub? Si existe una nueva versión, Ubuntu pedirá autorización.')){
 el('#modeInfo').textContent='Consultando GitHub…'
 send('update')
 }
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
 if(tv)updateNetwork('','Sin conexión')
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
 if((msg.error||msg.busy)&&drag){setDrag(false);send({op:'click',button:'Up'})}
 if(msg.busy){notice('Otra acción sigue en curso. Inténtalo de nuevo.');return}
 if(tv&&typeof msg.address==='string')updateNetwork(msg.address,msg.network||'')
 if(msg.items)render(msg.items)
 if(msg.catalog)choices(msg.catalog)
 if(msg.update)el('#modeInfo').textContent=msg.update
 if(msg.invalid)feedback.textContent='Revisa que el nombre y la dirección HTTPS sean válidos y que no esté repetida.'
 if(msg.saved){feedback.textContent='Catálogo actualizado.';(el('#add') as HTMLFormElement).reset()}
 if(msg.bootError){el('#auto').textContent='Reintentar cambio de modo TV';el('#modeInfo').textContent='No se aplicó el cambio. Comprueba la autorización y que Ubuntu no tenga otro acceso automático.'}
 if(msg.error)return notice('No se pudo completar la acción. Comprueba la ventana activa y la sesión Xorg.')
 if(msg.apps){
 delay=500;ready=true;mock=msg.mock
 if(!tv){sessionStorage.setItem('remote',msg.token);pair.hidden=true;controls.hidden=false}
 state.textContent=mock?'Simulación':tv?'Servidor activo':'Conectado'
 setSound(msg.sound)
 if(msg.dedicated)el('#quit').textContent='Cerrar sesión'
 if(tv&&performance.now()>1600)boot.hidden=true

 el('#about').textContent='CrabTV '+msg.version+' · MHAlberto · github.com/MHAlberto/CrabTV'
 render(msg.apps)
 send('ping')
 }
 if(typeof msg.auto==='boolean'){
 auto=msg.auto
 el('#auto').textContent=auto?'Desactivar modo TV':'Activar modo TV'
 el('#modeInfo').textContent=msg.changed?(auto?'Reinicia para entrar directamente en CrabTV.':'Reinicia para volver al acceso habitual de Ubuntu.'):(auto?'El equipo inicia directamente en CrabTV.':'El equipo usa el inicio normal de Ubuntu.')
 }
 if(msg.pin){expires=Date.now()+120000;el('#code').textContent=msg.pin;tick();link.showModal()}
 if(tv&&typeof msg.paired==='boolean'){
 state.textContent=(mock?'Simulación · ':'')+(network||(msg.paired?'Mando vinculado':'Sin mando vinculado'))
 if(!msg.pending){expires=0;link.close()}
 }
 }
}
pair.onsubmit=e=>{e.preventDefault();const field=document.querySelector<HTMLInputElement>('#pair input')!;connect(field.value);field.value=''}
el('#write').onsubmit=e=>{e.preventDefault();const field=document.querySelector<HTMLInputElement>('#write input')!;send({op:'text',text:field.value});field.value=''}
el('#settings').onclick=()=>dialog.showModal()
el('#close').onclick=()=>dialog.close()
issue.onfocus=()=>{el('#hint').textContent='Vincular teléfono'}
issue.onclick=()=>{send('issue')}
el('#revoke').onclick=()=>{send('revoke');expires=0;notice('Vinculación eliminada')}
el('#auto').onclick=()=>{
 if(!confirm(auto?'¿Restaurar la sesión anterior de Ubuntu al reiniciar?':'El PC entrará a tu cuenta sin pedir contraseña. Cualquier persona con acceso físico podrá usarla. ¿Activar el modo TV al reiniciar?'))return
 el('#modeInfo').textContent='Autoriza el cambio en el equipo…'
 send({op:'autostart',on:!auto})
}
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
 if(!tv||link.open||!e.key.startsWith('Arrow'))return
 e.preventDefault()
 const current=document.activeElement as HTMLElement
 const center=(n:HTMLElement)=>{const r=n.getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]}
 const [cx,cy]=center(current)
 const horizontal=['ArrowLeft','ArrowRight'].includes(e.key)
 const sign=['ArrowLeft','ArrowUp'].includes(e.key)?-1:1
 let score=Infinity,best:HTMLElement|undefined
 for(const b of (library.open?library:dialog.open?dialog:el('#tv')).querySelectorAll<HTMLElement>('button,input')){
 if(!b.offsetWidth||b===current)continue
 const [a,h]=center(b)
 const forward=(horizontal?a-cx:h-cy)*sign,lateral=Math.abs(horizontal?h-cy:a-cx)
 if(forward>2&&forward+2*lateral<score){score=forward+2*lateral;best=b}
 }
 if(best){best.focus();chime()}
})
function tick(){
 el('time').textContent=tv?new Date().toLocaleTimeString('es',{hour:'2-digit',minute:'2-digit'}):''
 if(expires&&Date.now()>=expires){expires=0;link.close()}
 if(expires)el('#count').textContent='Caduca en '+Math.ceil((expires-Date.now())/1000)+' s · HTTP sin cifrar'
}
tick();setInterval(tick,1000)
setInterval(()=>{if(ready)send('ping')},tv?2000:5000)
window.addEventListener('pageshow',e=>{if(e.persisted)connect()})
connect()
