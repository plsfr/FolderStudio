export type Style = {
  color:string; symbol:string; template:'classic'|'windows'; contrast:number; tint:string|null
  size:number; x:number; y:number; opacity:number; whole:boolean; original:boolean
}
export const defaults:Style={color:'#FFD86A',symbol:'6:windows-11',template:'windows',contrast:-40,tint:null,size:100,x:0,y:0,opacity:100,whole:false,original:false}
export type Preset={style:Style;name:string}
export type FontName='nunito'|'rubik'|'manrope'
export const fonts:Record<FontName,string>={nunito:'Nunito',rubik:'Rubik',manrope:'Manrope'}
export type Settings={
  centered:boolean;font:FontName;style:Style;theme:string;density:number;colors:string[];recent:string[];favorites:string[]
  saved:string[];presets:Preset[];library:number
}
export const initialSettings:Settings={centered:true,font:'nunito',style:defaults,theme:'dark',density:50,colors:[],recent:[],favorites:[],saved:[],presets:[],library:-1}
export type Entry={path:string;time:number;style:Style;preview:string;active:boolean;key:string;id:string}
export type Report={path:string;error:string|null}
export type Glyph=[id:string,w:number,h:number,d:string,category:string,tags:string]
export const libraries=['Phosphor Fill','Material Design','Remix Fill','Fluent Filled','Font Awesome','Simple Icons']
export const categories:Record<string,string>={"OperatingSystems":"Операционные системы","Numbers":"Числа","Latin":"Латиница","Cyrillic":"Кириллица","Greek":"Греческие буквы","Hiragana":"Хирагана","Katakana":"Катакана","Chinese":"Иероглифы","Technical":"Архитектуры и форматы","Folders":"Папки и архивы","Files":"Файлы","Documents":"Документы","Development":"Разработка","Hardware":"Компьютеры и устройства","Software":"Программы","Networking":"Сети и интернет","Security":"Безопасность","Music":"Музыка и звук","Photography":"Фотография","Video":"Видео и кино","Media":"Воспроизведение","Gaming":"Игры","Design":"Дизайн","Communication":"Общение","Productivity":"Задачи и время","Education":"Образование","Business":"Бизнес","Nature":"Растения и природа","Animals":"Животные","Weather":"Погода","Travel":"Путешествия","Transport":"Транспорт","Food":"Еда и напитки","Health":"Здоровье","Sports":"Спорт","People":"Люди","Clothes":"Одежда","Home":"Дом и мебель","Buildings":"Здания","Tools":"Инструменты","Arrows":"Стрелки","Geometry":"Фигуры и символы","Utilities":"Системные действия","Brands":"Бренды","Miscellaneous":"Другие символы"}
export const label=(id:string)=>id.startsWith('@')?'Свой рисунок':id.split(':')[1]?.replaceAll('-',' ')||'Без значка'
export const recently=(list:string[],item:string,n:number)=>[item,...list.filter(i=>i!==item)].slice(0,n)
export const toggle=(list:string[],item:string)=>list.includes(item)?list.filter(i=>i!==item):[item,...list]

