import fs from 'node:fs'
import {Resvg} from '@resvg/resvg-js'
const svg=fs.readFileSync('assets/folder.svg','utf8').replace(/@(\w+)/g,(_,key)=>({top:'#8596fb',dark:'#374cbf',edge:'#4154a8',light:'#9baaff',base:'#7084f6',bottom:'#5269de',symbol:'<path fill="#fff" d="M128 100Q136 143 179 153Q136 163 128 206Q120 163 77 153Q120 143 128 100Z"/>'})[key])
fs.mkdirSync('src-tauri/icons',{recursive:true})
fs.writeFileSync('src-tauri/icons/app.svg',svg)
fs.writeFileSync('src-tauri/icons/icon.png',new Resvg(svg,{fitTo:{mode:'width',value:1024}}).render().asPng())
