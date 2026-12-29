const one=s=>document.querySelector(s)
const dialog=one('dialog'), video=one('video')
one('#play').onclick=()=>{dialog.showModal();video.play().catch(()=>{})}
one('#close').onclick=()=>dialog.close()
dialog.onclose=()=>{video.pause();video.currentTime=0}
one('#copy').onclick=async()=>{
 try{await navigator.clipboard.writeText(one('#commands').textContent);one('#copy').textContent='Copiado'}
 catch{const range=document.createRange();range.selectNodeContents(one('#commands'));getSelection().removeAllRanges();getSelection().addRange(range)}
}
const choices=document.querySelectorAll('[data-photo]')
for(const button of choices)button.onclick=()=>{
 for(const other of choices)other.setAttribute('aria-pressed',String(other===button))
 one('#photo').src='images/'+button.dataset.photo+'.png'
 one('#photo').alt=button.querySelector('strong').textContent
 one('.shot').href=one('#photo').src
}
fetch('https://api.github.com/repos/MHAlberto/CrabTV/releases/latest').then(r=>r.json()).then(release=>{
 if(!/^v\d+\.\d+\.\d+$/.test(release.tag_name))return
 const version=release.tag_name.slice(1)
 const file='crabtv_'+version+'_amd64.deb'
 if(![file,file+'.sig','SHA256SUMS'].every(name=>release.assets.some(asset=>asset.name===name)))return
 const path='https://github.com/MHAlberto/CrabTV/releases/download/v'+version+'/'
 for(const link of document.querySelectorAll('[data-download]'))link.href=path+file
 for(const label of document.querySelectorAll('[data-version]'))label.textContent=version
 one('[data-sums]').href=path+'SHA256SUMS'
 one('#commands').textContent='sha256sum -c SHA256SUMS &&\nsudo apt install ./'+file
}).catch(()=>{})
