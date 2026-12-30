import fs from 'node:fs'
import path from 'node:path'
import assert from 'node:assert/strict'
import {fileURLToPath} from 'node:url'

process.chdir(fileURLToPath(new URL('..',import.meta.url)))
const check=process.argv.includes('--check')
const read=p=>fs.readFileSync(p,'utf8').replaceAll('\r','').trim()
const esc=s=>s.replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const inline=s=>esc(s).replace(/\[([^\]]+)\]\((https:\/\/[^\s)]+)\)/g,'<a href="$2">$1</a>')
const repo='https://github.com/MHAlberto/CrabTV'
const plans=fs.readdirSync('planes').filter(f=>/^\d+\.\d+\.\d+\.md$/.test(f))
 .sort((a,b)=>a.localeCompare(b,'en',{numeric:true})).map(file=>{
 const [heading,status,summary,changes,tasks,criteria,tests,dev,...notes]=read('planes/'+file).split(/\n\n+/)
 assert(heading.startsWith('# ')&&summary&&changes==='## Cambios'&&criteria==='## Comprobación'&&dev==='## Desarrollo'&&notes.length,file)
 assert(['Publicada','Próxima','En desarrollo','En validación','Planificada'].includes(status),file)
 return {v:file.slice(0,-3),title:esc(heading.slice(2)),status,summary:esc(summary),tasks,tests}
})
const stable=plans.filter(p=>p.status==='Publicada').at(-1)
const active=plans.filter(p=>['Próxima','En desarrollo'].includes(p.status))
assert(stable&&active.length===1,'Se requiere una versión publicada y una próxima o en desarrollo')
assert(read('CONTINUAR.md').split('##')[0].includes('planes/'+active[0].v+'.md'),'Plan activo desincronizado')
function page(dir,title,body){
 const up='../'.repeat(dir.split('/').length)
 const html=`<!doctype html>
<html lang="es">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>${title} · CrabTV</title>
<link rel="icon" href="${up}images/crabtv.png">
<link rel="stylesheet" href="${up}site.css">
<link rel="stylesheet" href="${up}ruta.css">
</head>
<body class="plan">
<header><a class="logo" href="${up}"><img src="${up}images/crabtv.png" alt="">CrabTV</a>
<nav><a href="${up}ruta/">Hoja de ruta</a><a href="${up}instalar/">Instalación</a></nav>
<a class="repo" href="${repo}">GitHub ↗</a></header>
<main>
${body}
</main>
<footer>CrabTV · <a href="${repo}/releases">Versiones y firmas</a> · <a href="${repo}/issues">Reportar un problema</a></footer>
${dir==='instalar'?'<script src="../copiar.js"></script>':''}
</body></html>`
 const output=path.join('site',dir,'index.html')
 if(check)assert(read(output)===html,'Regenera '+output+' con node scripts/roadmap.mjs')
 else {fs.mkdirSync(path.dirname(output),{recursive:true});fs.writeFileSync(output,html+'\n')}
}
const next=active[0]
page('ruta','Hoja de ruta',`<p class="tag">CrabTV · Desarrollo</p>
<h1>Hoja de ruta</h1>
<p>La versión disponible es la ${stable.v}. Explora los cambios previstos y las pruebas de cada actualización. El orden puede cambiar según lo que encontremos al probar en equipos reales.</p>
<div class="actions"><a class="button" href="${next.v}/">Ver la ${next.v} →</a><a href="../instalar/">Instalar ${stable.v}</a></div>
<div class="track">
${plans.map(p=>`<a href="${p.v}/"${p===next?' class="current"':''}><b>${p.v}</b><span><strong>${p.title}</strong><small>${p.summary}</small></span><em>${p.status}</em><i aria-hidden="true">→</i></a>`).join('\n')}
</div>`)
function list(raw){
 return '<ul>\n'+raw.split('\n').map(line=>{
 const match=line.match(/^- \[([x ])\] (.+)$/)
 assert(match,line)
 return '<li'+(match[1]==='x'?' class="done"':'')+'>'+inline(match[2])+'</li>'
 }).join('\n')+'\n</ul>'
}
for(const [i,p] of plans.entries()){
 const prev=plans[i-1],following=plans[i+1]
 const published=p.status==='Publicada'
 const validating=p.status==='En validación'
 page('ruta/'+p.v,'Versión '+p.v+' · '+p.title,`<a href="../">← Todas las versiones</a>
<p class="tag">CrabTV ${p.v} · ${p.status}</p>
<h1>${p.title}</h1>
<p>${p.summary}</p>
<div class="actions"><a class="button" href="../../instalar/">Instalar ${stable.v}</a><a href="${repo}/${published?'releases/tag/v'+p.v:'blob/main/planes/'+p.v+'.md'}">${published?'Notas de publicación':'Plan técnico'} ↗</a></div>
<h2>${published||validating?'Cambios incluidos':'Cambios previstos'}</h2>
${list(p.tasks)}
<h2>${published?'Pruebas realizadas':validating?'Estado de las pruebas':'Cómo se comprobará'}</h2>
${list(p.tests)}
<div class="turn">${prev?`<a href="../${prev.v}/">← ${prev.v} · ${prev.title}</a>`:'<a href="../">Hoja de ruta</a>'}
${following?`<a href="../${following.v}/">${following.v} · ${following.title} →</a>`:'<a href="../">Hoja de ruta</a>'}</div>`)
}
const guide=read('INSTALACION.md')
assert(guide.includes('crabtv_'+stable.v+'_amd64.deb'),'Actualiza INSTALACION.md a la última versión publicada')
page('instalar','Instalación en Ubuntu',`<p class="tag">CrabTV ${stable.v} · AMD64</p>\n`+guide.split(/\n\n+/).map(s=>{
 if(s.startsWith('# '))return '<h1>'+esc(s.slice(2))+'</h1>'
 if(s.startsWith('## '))return '<h2>'+esc(s.slice(3))+'</h2>'
 if(s.startsWith('- '))return '<ul>'+s.split('\n').map(l=>'<li>'+inline(l.slice(2))+'</li>').join('')+'</ul>'
 if(s.startsWith('```bash\n'))return '<div class="terminal"><pre>'+esc(s.slice(8,-4))+'</pre><button>Copiar</button></div>'
 return '<p>'+inline(s)+'</p>'
}).join('\n'))
console.log(plans.length+' versiones · estable '+stable.v+' · siguiente '+next.v)
