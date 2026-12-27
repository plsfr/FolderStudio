import fs from 'node:fs'
import {createHash} from 'node:crypto'
import {Resvg} from '@resvg/resvg-js'
import {icons} from '@phosphor-icons/core'
import {fas} from '@fortawesome/free-solid-svg-icons'

const dir = 'node_modules/'
const packages = ['@phosphor-icons/core','@mdi/svg','remixicon','@fluentui/svg-icons','@fortawesome/free-solid-svg-icons','simple-icons']
const licenses = ['LICENSE','LICENSE','License',null,'LICENSE.txt','LICENSE.md']
const libraries = ['Phosphor','Material','Remix','Fluent','Font Awesome','Simple Icons']
const categories = {
  Folders:'folder directory archive', Files:'file paperclip attachment', Documents:'doc document pdf text note book clipboard', Music:'music audio guitar piano album headphones microphone volume sound', Photography:'camera photo image lens picture landscape', Video:'video movie film cinema clapper television', Media:'play pause stop media radio broadcast podcast', Development:'code git terminal command bug database branch api server binary', Gaming:'game console dice joystick puzzle trophy chess', Productivity:'calendar clock task check timer list todo chart', Design:'design paint brush palette pencil pen vector shape crop ruler', Hardware:'hardware monitor laptop computer device printer mouse keyboard chip cpu memory', Software:'app software window browser cloud download upload', Communication:'chat mail message phone envelope call comment contact', Education:'education school student graduation teacher library learn science', Business:'business office bank finance wallet money market briefcase building', Utilities:'tools tool settings gear cog wrench hammer lock security shield key power'
}
const aliases = {heart:'love like favorite',star:'favorite rating',house:'home',folder:'directory',trash:'delete bin remove',magnifying:'search find',gear:'settings preferences',gamepad:'controller gaming',camera:'photography',code:'programming developer',image:'picture photo',music:'song audio',floppy:'save',paint:'color colour',film:'video',book:'reading education'}
const entries = [], seen = new Set(), ids = new Set()
function add(lib,name,box,paths,keywords=[]){
  if(!name || /(^|-)(outline|line|thin|duotone|regular|light|stroke|twotone|dashed|wireframe|border|hollow)(-|$)/.test(name))return
  const id = lib+':'+name
  if(ids.has(id)|| !paths.length || !paths.every(p=>/^[Mm][0-9eE.,+\sA-Za-z-]+$/.test(p)&& !/[^MmLlHhVvCcSsQqTtAaZzEe0-9.,+\s-]/.test(p)))return
  const [x,y,w,h]=box.map(Number)
  if(x||y||!w||!h||w>1024||h>1024)return
  const d=paths.join(' ')
  const svg='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+w+' '+h+'"><path d="'+d+'"/></svg>'
  try {
    const pix=new Resvg(svg,{font:{loadSystemFonts:false},fitTo:{mode:'zoom',value:48/Math.max(w,h)}}).render().pixels
    let area=0
    for(let i=3;i<pix.length;i+=4) area+=pix[i]
    if(area<48*48*255*.045)return
    const hash=createHash('sha256').update(pix).digest('hex')
    if(seen.has(hash))return
    seen.add(hash)
  } catch{return}
  ids.add(id)
  const words=name.split('-')
  const search=[...words,...words.map(v=>aliases[v]),...keywords].join(' ').toLowerCase().replace(/[-_]/g,' ')
  const category=lib===5?'Brands':Object.keys(categories).find(c=>categories[c].split(' ').some(k=>words.includes(k)))||'Miscellaneous'
  entries.push([id,w,h,d,category,search])
}
const phosphor = new Map(icons.map(i=>[i.name,[...i.tags,...i.categories]]))
const material = new Map(JSON.parse(fs.readFileSync(dir+'@mdi/svg/meta.json')).filter(i=>!i.deprecated).map(i=>[i.name,[...i.aliases,...i.tags]]))
function read(lib,folder,pattern,metadata){
  const files=fs.readdirSync(dir+folder,{recursive:true}).sort()
  for(const file of files){
    const match=file.match(pattern)
    if(!match)continue
    const name=match[1].replaceAll('_','-')
    if(metadata && !metadata.has(name))continue
    const svg=fs.readFileSync(dir+folder+'/'+file,'utf8')
    const box=svg.match(/viewBox="([^"]+)"/)?.[1].split(/[ ,]+/)
    if(!box||/<(?!\/?(?:svg|path|title)\b)|\b(?:stroke|transform|opacity|style|clip-path|mask|fill-rule)\s*=|fill="(?!currentColor|#000(?:000)?")/i.test(svg))continue
    add(lib,name,box,Array.from(svg.matchAll(/<path\b[^>]*\bd="([^"]+)"/g),m=>m[1]),metadata?.get?.(name))
  }
}
read(0,packages[0]+'/assets/fill',/^(.+)-fill\.svg$/,phosphor)
read(1,packages[1]+'/svg',/^(.+)\.svg$/,material)
read(2,packages[2]+'/icons',/([^\\/]+)-fill\.svg$/)
read(3,packages[3]+'/icons',/^(.+)_24_filled\.svg$/)
for(const {iconName,icon:[w,h,a,,d]} of Object.values(fas)){
  if(typeof d==='string')add(4,iconName,[0,0,w,h],[d],a.filter(x=>typeof x==='string'))
}
const brands=new Set('github gitlab git python rust typescript javascript react vuejs svelte vite tauri npm docker linux ubuntu debian android apple google firefox googlechrome spotify youtube steam discord slack figma blender gimp inkscape obsstudio vlc notion obsidian dropbox googledrive googlephotos googledocs googlesheets googleslides wordpress stackoverflow wikipedia telegram signal whatsapp reddit pinterest instagram facebook linkedin x adobephotoshop adobeillustrator unity unrealengine godotengine epicgames nintendo switch playstation xbox raspberrypi arduino postgresql mysql sqlite mongodb firebase amazonwebservices openai chatgpt tailwindcss css html5 webassembly json nodedotjs bun deno kotlin swift java cplusplus go php ruby django flask vitepress electron vscode'.split(' '))
read(5,packages[5]+'/icons',/^(.+)\.svg$/)
fs.mkdirSync('assets/licenses',{recursive:true})
const notices=packages.map((p,i)=>{
  const version=JSON.parse(fs.readFileSync(dir+p+'/package.json')).version
  fs.copyFileSync(licenses[i]?dir+p+'/'+licenses[i]:'assets/Fluent.txt','assets/licenses/'+libraries[i]+'.txt')
  console.log(libraries[i],version,entries.filter(e=>e[0].startsWith(i+':')).length)
  return libraries[i]+' '+version+' — '+p
})
fs.copyFileSync(dir+'simple-icons/DISCLAIMER.md','assets/licenses/Brands.md')
fs.writeFileSync('assets/licenses/NOTICE.txt',notices.join('\n')+'\nFont Awesome Free by Fonticons, Inc. https://fontawesome.com/ CC BY 4.0 https://creativecommons.org/licenses/by/4.0/\nSVG paths normalized, scaled and recolored for Folder Studio. Brand names and marks belong to their owners. No endorsement implied.\n')
fs.writeFileSync('catalog.json',JSON.stringify(entries))
await import('./categorize.mjs')
await import('./localize-icons.mjs')

