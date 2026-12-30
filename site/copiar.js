for(const button of document.querySelectorAll('.terminal button')){
 button.addEventListener('click',async()=>{
  const code=button.previousElementSibling
  try{
   await navigator.clipboard.writeText(code.textContent)
   button.textContent='Copiado'
  }catch{
   const range=document.createRange()
   range.selectNodeContents(code)
   getSelection().removeAllRanges()
   getSelection().addRange(range)
   button.textContent='Texto seleccionado'
  }
  setTimeout(()=>button.textContent='Copiar',2200)
 })
}
