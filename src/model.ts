export type Style = {
  color:string; symbol:string; template:'classic'|'windows'; contrast:number; tint:string|null
  size:number; x:number; y:number; opacity:number; whole:boolean; original:boolean
}
export const defaults:Style={color:'#FFD86A',symbol:'4:hand-point-left',template:'windows',contrast:-40,tint:null,size:100,x:0,y:0,opacity:100,whole:false,original:false}
export type Preset={style:Style;name:string}
export type Settings={
  centered:boolean;style:Style;theme:string;density:number;colors:string[];recent:string[];favorites:string[]
  saved:string[];presets:Preset[];library:number
}
export const initialSettings:Settings={centered:true,style:defaults,theme:'dark',density:50,colors:[],recent:[],favorites:[],saved:[],presets:[],library:4}
export type Entry={path:string;time:number;style:Style;preview:string;active:boolean;key:string;id:string}
export type Report={path:string;error:string|null}
export type Glyph=[id:string,w:number,h:number,d:string,category:string,tags:string]
export const libraries=['Phosphor Fill','Material Design','Remix Fill','Fluent Filled','Font Awesome','Simple Icons']
export const categories:Record<string,string>={Folders:'Папки',Files:'Файлы',Documents:'Документы',Media:'Медиа',Music:'Музыка',Photography:'Фото',Video:'Видео',Development:'Разработка',Gaming:'Игры',Productivity:'Задачи',Design:'Дизайн',Hardware:'Устройства',Software:'Программы',Communication:'Общение',Education:'Учёба',Business:'Бизнес',Utilities:'Инструменты',Brands:'Бренды',Miscellaneous:'Разное'}
export const label=(id:string)=>id.startsWith('@')?'Свой рисунок':id.split(':')[1]?.replaceAll('-',' ')||'Без значка'
export const recently=(list:string[],item:string,n:number)=>[item,...list.filter(i=>i!==item)].slice(0,n)
export const toggle=(list:string[],item:string)=>list.includes(item)?list.filter(i=>i!==item):[item,...list]

