import type {Glyph} from './model'
import raw from '../catalog.json?raw'
export const glyphs:Glyph[]=JSON.parse(raw)
export const byId=new Map(glyphs.map(g=>[g[0],g]))
export function Icon({name,size=18}:{name:string;size?:number}){
  const g=byId.get('0:'+name)
  return g?<svg aria-hidden="true" width={size} height={size} viewBox={'0 0 '+g[1]+' '+g[2]} fill="currentColor"><path d={g[3]}/></svg>:null
}
