import {useI18n,iconName} from './i18n'
import {useEffect,useMemo,useRef,useState,type KeyboardEvent} from 'react'
import {Icon,byId,glyphs} from './icons'
import {categories,toggle,type Settings,type Glyph} from './model'
const words:Record<string,string>={серд:'heart',звезд:'star',звёзд:'star',папк:'folder',дом:'house',огон:'fire',огня:'fire',музык:'music',нот:'note',игр:'game',фото:'camera',файл:'file',книга:'book',видео:'video',док:'document',солн:'sun',лун:'moon',кот:'cat',собак:'dog',машин:'car',ключ:'key',код:'code',облак:'cloud',замок:'lock',цветок:'flower',флаг:'flag',письм:'mail',час:'clock',снеж:'snow',диск:'disk',компьютер:'computer',деньг:'money',телеф:'phone',картин:'image',настрой:'gear',ссылк:'link',стрел:'arrow',корон:'crown',ракет:'rocket',молни:'lightning',подар:'gift',щит:'shield',галоч:'check',улыб:'smiley',человек:'user',дракон:'dragon',птиц:'bird',череп:'skull',планет:'planet',мир:'globe',шестер:'gear',плюс:'plus',поиск:'search'}
const featured='star heart music-notes camera game-controller code folder book-open lightning rocket film-strip globe palette headphones image cloud fire planet coffee crown diamond shield-checkered anchor plant cat leaf butterfly sun moon briefcase lock-key graduation-cap airplane car tree mountain lightbulb puzzle-piece ghost fish smiley gift trophy basketball bicycle paw-print'.split(' ').map(s=>byId.get('0:'+s)).filter((g):g is Glyph=>!!g)
const categoryCounts=glyphs.reduce<Record<string,number>>((counts,g)=>{counts[g[4]]=(counts[g[4]]||0)+1;return counts},{})
const first=new Set(featured)
const sorted=[byId.get('6:windows-11')!,...featured,...glyphs.filter(g=>!first.has(g)&&g[0]!=='6:windows-11')]
type Props={settings:Settings;update:(p:Partial<Settings>)=>void;choose:(id:string)=>void;focus:number}
export function Catalog({settings,update,choose,focus}:Props){
  const {t,language}=useI18n()
  const [query,setQuery]=useState('')
  const [cat,setCat]=useState('')
  const [tab,setTab]=useState(0)
  const [box,setBox]=useState({w:620,h:450})
  const [scroll,setScroll]=useState(0)
  const [cursor,setCursor]=useState(0)
  const grid=useRef<HTMLDivElement>(null)
  const search=useRef<HTMLInputElement>(null)
  const {density,style,favorites,recent}=settings
  const cols=Math.max(1,Math.floor(box.w/density))
  const list=useMemo(()=>{
    const q=query.toLowerCase().trim().split(/\s+/).filter(Boolean)
    const source=tab?(tab===1?favorites:recent).map(id=>byId.get(id)).filter((g):g is Glyph=>!!g):sorted
    const results=source.filter(g=>(!cat||cat===g[4])&&q.every(w=>{
      const alias=words[Object.keys(words).find(k=>w.startsWith(k))||'']||w
      return g[5].includes(w)||g[5].includes(alias)||iconName(g[0],'ru').toLowerCase().includes(w)
    }))
    if(q.length){
      const prefix=q.join('-')
      const rank=(g:Glyph)=>g[0].endsWith(':'+prefix)||g[0].endsWith(':tech-'+prefix)?0:g[0].split(':')[1].startsWith(prefix)?1:2
      results.sort((a,b)=>rank(a)-rank(b))
    }
    return results
  },[tab,cat,query,favorites,recent,language])
  useEffect(()=>{
    const el=grid.current!
    const observer=new ResizeObserver(()=>setBox({w:el.clientWidth,h:el.clientHeight}))
    observer.observe(el)
    return ()=>observer.disconnect()
  },[])
  useEffect(()=>{grid.current!.scrollTop=0;setScroll(0);setCursor(0)},[tab,cat,query,density])
  useEffect(()=>{if(focus){search.current?.focus();search.current?.select()}},[focus])
  const start=Math.max(0,Math.floor(scroll/density)-2)*cols
  const end=start+(Math.ceil(box.h/density)+5)*cols
  const fav=(id:string)=>update({favorites:toggle(favorites,id)})
  function key(e:KeyboardEvent){
    const steps:Record<string,number>={ArrowDown:cols,ArrowUp:-cols,ArrowLeft:-1,ArrowRight:1,PageUp:-cols*Math.floor(box.h/density),PageDown:cols*Math.floor(box.h/density),Home:-cursor,End:list.length-1-cursor}
    if(!list.length)return
    if(e.key==='Enter'||e.key===' '||e.key==='f'){
      e.preventDefault()
      if(e.key==='f')fav(list[cursor][0]);else choose(list[cursor][0])
    }else if(e.key in steps){
      e.preventDefault()
      const i=Math.max(0,Math.min(list.length-1,cursor+steps[e.key]))
      setCursor(i)
      const y=Math.floor(i/cols)*density
      if(y<scroll)grid.current!.scrollTop=y
      if(y+ density>scroll+box.h)grid.current!.scrollTop=y+density-box.h
    }
  }
  return <section className="catalog">
    <div className="row searchline">
      <label className="search"><Icon name="magnifying-glass"/><input ref={search} value={query} placeholder={t("Поиск значков")} aria-label={t("Поиск значков")} onChange={e=>setQuery(e.target.value)} onKeyDown={e=>{if(e.key==='ArrowDown'){grid.current?.focus();e.preventDefault()}if(e.key==='Enter'&&list.length)choose(list[0][0])}}/>
      {query&&<button title={t("Очистить")} onClick={()=>setQuery('')}><Icon name="x" size={14}/></button>}</label>
    </div>
    <div className="row filters">
      <select aria-label={t("Категория")} value={cat} onChange={e=>setCat(e.target.value)}><option value="">{t("Все категории")}</option>{Object.entries(categories).map(([key,title])=><option key={key} value={key}>{t(title)} · {categoryCounts[key]||0}</option>)}</select>
      <div className="spacer"/>
      <button title={t("Уменьшить значки")} disabled={density<=36} onClick={()=>update({density:Math.max(36,density-6)})}><Icon name="minus" size={15}/></button>
      <button title={t("Увеличить значки")} disabled={density>=80} onClick={()=>update({density:Math.min(80,density+6)})}><Icon name="plus" size={15}/></button>
    </div>
    <div className="row tabs">{['Все','Избранное','Недавние'].map((name,i)=><button key={i} className={tab===i?'active':''} onClick={()=>setTab(i)}>{i===1&&<Icon name="star" size={15}/>}{i===2&&<Icon name="clock" size={15}/>}{t(name)}</button>)}<span className="spacer"/><small>{list.length.toLocaleString(language==='ru'?'ru-RU':'en-US')}</small></div>
    <div className="grid" ref={grid} role="listbox" aria-label={t("Значки")} tabIndex={0} aria-activedescendant={'icon'+cursor} onKeyDown={key} onScroll={e=>setScroll(e.currentTarget.scrollTop)}>
      {!list.length&&<div className="empty">{t(query||cat?'Ничего не найдено':tab===1?'Добавляйте значки в избранное кнопкой со звездой':'Здесь появятся выбранные значки')}</div>}
      <div style={{height:Math.ceil(list.length/cols)*density,position:'relative'}}>{list.slice(start,end).map(([id,w,h,d],j)=>{
        const i=j+start
        return <button role="option" aria-selected={style.symbol===id} aria-label={iconName(id,language)} title={iconName(id,language)} key={id} id={'icon'+i} tabIndex={-1} className={'tile '+(i===cursor?'cursor':'')} style={{top:Math.floor(i/cols)*density+2,left:i%cols*100/cols+'%',width:100/cols+'%',height:density-4}} onClick={()=>{setCursor(i);choose(id);grid.current?.focus()}} onContextMenu={e=>{e.preventDefault();fav(id)}}>
          <svg width={density*.52} height={density*.52} viewBox={'0 0 '+w+' '+h} fill="currentColor"><path d={d}/></svg>
          {favorites.includes(id)&&<i/>}
        </button>
      })}</div>
    </div>
    <div className="row selected-info"><span className="ellipsis">{iconName(style.symbol,language)}</span><div className="spacer"/>
      {byId.has(style.symbol)&&<button disabled={!style.symbol} title={t("Добавить или убрать из избранного")} className={favorites.includes(style.symbol)?'selected':''} onClick={()=>fav(style.symbol)}><Icon name="star" size={16}/>{t("Избранное")}</button>}
    </div>
  </section>
}
