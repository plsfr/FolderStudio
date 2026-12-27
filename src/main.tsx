import {useEffect,useRef,useState,type ReactNode} from 'react'
import {createRoot} from 'react-dom/client'
import {invoke} from '@tauri-apps/api/core'
import {listen} from '@tauri-apps/api/event'
import {defaults,fonts,initialSettings,label,recently,type FontName,type Settings,type Style,type Entry,type Preset,type Report} from './model'
import {Icon} from './icons'
import {Picker} from './Picker'
import {Catalog} from './Catalog'
import {shade,palettes} from './color'
import '@fontsource/nunito/latin-400.css'
import '@fontsource/nunito/cyrillic-400.css'
import '@fontsource/nunito/latin-600.css'
import '@fontsource/nunito/cyrillic-600.css'
import '@fontsource/rubik/latin-400.css'
import '@fontsource/rubik/latin-600.css'
import '@fontsource/rubik/cyrillic-400.css'
import '@fontsource/rubik/cyrillic-600.css'
import '@fontsource/manrope/latin-400.css'
import '@fontsource/manrope/latin-600.css'
import '@fontsource/manrope/cyrillic-400.css'
import '@fontsource/manrope/cyrillic-600.css'
import './style.css'

type Modal='folder'|'symbol'|'paths'|'preset'|'history'|'settings'|'import'|'results'|'save'|'rename'|'duplicate'|null
type Initial={settings:Settings|null;history:Entry[];windows:boolean;menu:boolean;folders:string[]}
type Action='restore'|'undo'|{apply:Style}|{previous:string}
const title:Record<NonNullable<Modal>,string>={folder:'Цвет папки',symbol:'Цвет значка',paths:'Выбранные папки',preset:'Пресеты',history:'История',settings:'Настройки',import:'Импорт изображения',results:'Результаты',save:'Сохранить пресет',rename:'Переименовать',duplicate:'Создать копию'}
const sizes=[16,24,32,48,64]
const short=(s:string)=>s.split('\\').at(-1)
const message=(e:unknown)=>String(e).replace('Protected folder. Select a personal subfolder.','Защищённая папка. Выберите личную папку.').replace('No matching backup. If the folder moved, select it at its new location.','Нет резервной копии. Если папка перемещена, выберите её по новому пути.').replace('desktop.ini changed outside Folder Studio. Review the backup before restoring.','Файл desktop.ini изменён другой программой. Проверьте резервную копию.').replace('Only local fixed drives are supported.','Поддерживаются только локальные диски.').replace('Links and junctions are blocked.','Ссылки и точки соединения не поддерживаются.')
function Dialog({heading,children,close,wide=false}:{heading:string;children:ReactNode;close:()=>void;wide?:boolean}){
  const ref=useRef<HTMLDialogElement>(null)
  useEffect(()=>{const el=ref.current!;el.showModal();return ()=>el.close()},[])
  return <dialog ref={ref} className={wide?'wide':''} onCancel={close} onClick={e=>{if(e.target===ref.current)close()}}>
    <div className="dialog-content"><div className="row heading"><b>{heading}</b><button title="Закрыть" onClick={close}><Icon name="x"/></button></div>{children}</div>
  </dialog>
}
function App(){
  const [settings,setSettings]=useState(initialSettings)
  const [ready,setReady]=useState(false)
  const [stock,setStock]=useState(true)
  const [menu,setMenu]=useState(false)
  const [images,setImages]=useState<string[]>([])
  const [paths,setPaths]=useState<string[]>([])
  const [history,setHistory]=useState<Entry[]>([])
  const [dialog,open]=useState<Modal>(null)
  const [info,setInfo]=useState('')
  const [reports,setReports]=useState<Report[]>([])
  const [total,setTotal]=useState(0)
  const [focus,setFocus]=useState(0)
  const [name,setName]=useState('')
  const [index,setIndex]=useState(0)
  const [imported,setImported]=useState('')
  const [size,setSize]=useState(256)
  const {style:s,presets}=settings
  const {color,symbol,tint,whole,original}=s
  const custom=symbol.startsWith('@')
  const colorInk=tint||shade(color,s.contrast)
  const working=total>0
  const update=(p:Partial<Settings>)=>setSettings(old=>({...old,...p}))
  const change=(p:Partial<Style>)=>setSettings(old=>({...old,style:{...old.style,...p}}))
  const fail=(e:unknown)=>setInfo(message(e))
  const close=()=>open(null)
  const saveQueue=useRef(Promise.resolve())
  const previewQueue=useRef({busy:false,pending:null as Style|null,revision:0})
  const loadPaths=async (vals:string[])=>{
    if(!vals.length)return
    try{
      const checked=await invoke<string[]>('select',{paths:vals})
      setPaths(prev=>Array.from(new Set([...prev,...checked])))
      setInfo('')
    }catch(e){fail(e)}
  }
  async function browse(){try{await loadPaths(await invoke<string[]>('browse'))}catch(e){fail(e)}}
  useEffect(()=>{
    invoke<Initial>('initial').then(v=>{
      setStock(v.windows);setMenu(v.menu);setHistory(v.history);setPaths(v.folders)
      const next={...initialSettings,...v.settings}
      if(!next.centered){
        next.centered=true
        next.style=defaults
        next.library=initialSettings.library
      }
      next.library=-1
      if(!v.windows)next.style={...next.style,template:'classic'}
      setSettings(next);setReady(true)
    }).catch(fail)
    const listeners=[listen<string[]>('folders',e=>loadPaths(e.payload)),listen<Report>('progress',e=>setReports(old=>[...old,e.payload])),listen('busy',()=>setInfo('Дождитесь окончания операции или отмените её.'))]
    return ()=>{listeners.forEach(l=>l.then(unlisten=>unlisten()))}
  },[])
  useEffect(()=>{
    if(!ready)return
    saveQueue.current=saveQueue.current.then(()=>invoke<void>('settings',{value:settings})).catch(fail)
  },[settings,ready])
  useEffect(()=>{
    if(!ready)return
    const queue=previewQueue.current
    queue.pending=s
    queue.revision++
    async function drain(){
      if(queue.busy)return
      queue.busy=true
      try{
        while(queue.pending){
          const style=queue.pending,revision=queue.revision
          queue.pending=null
          const result=await invoke<string[]>('preview',{style})
          if(revision===queue.revision)setImages(result)
        }
      }catch(e){fail(e)}finally{queue.busy=false}
    }
    const timer=requestAnimationFrame(drain)
    return ()=>cancelAnimationFrame(timer)
  },[s,ready])
  useEffect(()=>{
    function key(e:KeyboardEvent){
      if(dialog||working||!e.ctrlKey)return
      if(e.key==='f'){e.preventDefault();setFocus(v=>v+1)}
      if(e.key==='o'){e.preventDefault();browse()}
      if(e.key==='s'){e.preventDefault();editPreset('save')}
      if(e.key==='Enter'&&paths.length){e.preventDefault();run({apply:s})}
    }
    window.addEventListener('keydown',key)
    return ()=>window.removeEventListener('keydown',key)
  },[paths,s,dialog,working])
  function choose(id:string){
    const patch=whole?{size:defaults.size,opacity:100,x:0,y:0}:{}
    update({style:{...s,...patch,symbol:id,whole:false,original:false},recent:id?recently(settings.recent,id,64):settings.recent})
  }
  function setColor(c:string){
    update({style:dialog==='folder'?{...s,color:c}:{...s,tint:c,original:false},colors:recently(settings.colors,c,32)})
  }
  async function run(action:Action,folders=paths){
    if(working||!folders.length)return
    close();setTotal(folders.length);setReports([]);setInfo('')
    try{
      const [rows,entries]=await invoke<[Report[],Entry[]]>('batch',{paths:folders,action})
      setHistory(entries);setReports(rows)
      const count=rows.filter(r=>!r.error).length
      setInfo((rows.length<folders.length?'Остановлено · ':'')+'Готово '+count+' из '+folders.length)
      if(count!==rows.length||folders.length>1)open('results')
    }catch(e){fail(e)}finally{setTotal(0)}
  }
  async function importImage(){
    try{
      const id=await invoke<string|null>('import_image')
      if(id){setImported(id);open('import')}
    }catch(e){fail(e)}
  }
  function importAs(whole:boolean){
    change({symbol:imported,whole,original:whole,size:defaults.size,x:0,y:0,opacity:100})
    close()
  }
  async function exportFile(preset?:Preset){try{await invoke('export',{style:s,preset:preset||null})}catch(e){fail(e)}}
  function editPreset(mode:'rename'|'duplicate'|'save',i=0){
    setIndex(i);setName(mode==='save'?short(paths[0]||'')||label(symbol):presets[i].name+(mode==='duplicate'?' · копия':''))
    open(mode)
  }
  const storePreset=(p:Preset,replace=-1)=>{
    if(!p.name.trim())return
    const list=[...presets]
    if(replace>=0)list[replace]=p
    else list.unshift(p)
    update({presets:list});open('preset')
  }
  function slider(key:'contrast'|'opacity'|'size'|'x'|'y',name:string,min:number,max:number,unit=''){
    return <label className="slide"><span>{name}</span><input type="range" min={min} max={max} value={s[key]} onChange={e=>change({[key]:+e.target.value})}/><output>{s[key]}{unit}</output></label>
  }
  const current=images[size===256?0:sizes.indexOf(size)+1]
  if(!ready)return <div className="empty">{info||'Загрузка Folder Studio…'}</div>
  return <div className={'app '+settings.theme} style={{fontFamily:fonts[settings.font]+', sans-serif'}}>
    <header className="row">
      <img src="/app.png" width={28} height={28} alt=""/><b>Folder Studio</b>
      <span className="spacer"/>
      <button onClick={()=>open('preset')}><Icon name="bookmark-simple"/>Пресеты</button>
      <button onClick={()=>open('history')}><Icon name="clock-counter-clockwise"/>История</button>
      <button title="Настройки" onClick={()=>open('settings')}><Icon name="gear"/></button>
    </header>
    <div className="row folders">
      <button className="path" title={paths.join('\n')||'Выберите папки'} onClick={()=>paths.length?open('paths'):browse()}>
        <Icon name="folder" size={20}/><span className="ellipsis">{paths.length?paths[0]:'Выберите папки или перетащите их сюда'}</span>
        {paths.length>1&&<span className="count">+{paths.length-1}</span>}{paths.length>0&&<Icon name="caret-down" size={14}/>}
      </button>
      {paths.length>0&&<button title="Очистить выбор" onClick={()=>setPaths([])}><Icon name="x" size={15}/></button>}
      <button onClick={browse}><Icon name="folder-plus"/>{paths.length?'Добавить':'Выбрать папку'}</button>
    </div>
    <main>
      <section className="editor">
        <div className="preview">
          <div className="big"><img alt="Предпросмотр папки" src={current} style={{width:size===256?'100%':size,height:size===256?'100%':size}}/></div>
          <div className="row scales">{sizes.map((n,i)=><button key={n} className={n===size?'selected':''} title={n+' × '+n} onClick={()=>setSize(n===size?256:n)}><img src={images[i+1]} width={n} height={n} alt={n+' px'}/></button>)}</div>
        </div>
        <div className="controls">
          {!whole&&<><div className="row"><b>Цвет папки</b><span className="spacer"/><button className="color" onClick={()=>open('folder')}><span className="chip" style={{background:color}}/>{color}<Icon name="caret-down" size={13}/></button></div>
          <div className="quick">{palettes[0].map(c=><button key={c} title={c} aria-label={c} className={color===c?'chosen':''} style={{background:c}} onClick={()=>update({style:{...s,color:c},colors:recently(settings.colors,c,32)})}/>)}</div><Picker value={color} change={c=>update({style:{...s,color:c},colors:recently(settings.colors,c,32)})} recent={settings.colors} saved={settings.saved} save={saved=>update({saved})} error={fail}/></>}
          <div className="row symbol-head"><b>{whole?'Изображение':'Значок'}</b><span className="spacer"/><button onClick={()=>setFocus(v=>v+1)}><Icon name="magnifying-glass" size={15}/>Выбрать значок</button>
            {symbol&&<button title="Убрать значок" onClick={()=>choose('')}><Icon name="x" size={15}/></button>}</div>
          {symbol&&<>
            <div className="row">
              <button className="color" onClick={()=>open('symbol')}><span className="chip" style={{background:colorInk}}/>{original?'Исходный':colorInk}<Icon name="caret-down" size={13}/></button>
              <button className={!original&&!tint?'selected':''} onClick={()=>change({original:false,tint:null})}>Авто</button>
              {custom&&<button className={original?'selected':''} onClick={()=>change({original:true})}>Оригинал</button>}
              <span className="spacer"/><button title="Сбросить параметры значка" onClick={()=>change({contrast:defaults.contrast,tint:null,x:0,y:0,size:defaults.size,opacity:100,original:whole})}><Icon name="arrow-counter-clockwise"/></button>
            </div>
            {!original&&!tint&&slider('contrast','Контраст',-100,100)}
            {slider('size','Размер',10,150,'%')}
            {slider('opacity','Прозрачность',0,100,'%')}
            {slider('x','По горизонтали',-100,100)}
            {slider('y','По вертикали',-100,Math.max(100,s.y))}
          </>}
        </div>
      </section>
      <Catalog settings={settings} update={update} choose={choose} importImage={importImage} focus={focus}/>
    </main>
    <footer className="row">
      <button onClick={()=>editPreset('save')}><Icon name="floppy-disk"/>Сохранить пресет</button>
      <button onClick={()=>exportFile()}><Icon name="download-simple"/>ICO</button>
      <span className="spacer"/>
      {working?<><progress max={total} value={reports.length}/><small>{reports.length} / {total}</small><button onClick={()=>invoke('cancel')}>Отменить</button></>:<>
        <button disabled={!paths.length} onClick={()=>run('undo')} title="Отменить последнее изменение"><Icon name="arrow-counter-clockwise"/>Отменить</button>
        <button disabled={!paths.length} onClick={()=>run('restore')}>Восстановить</button>
        <button className="primary" disabled={!paths.length} onClick={()=>run({apply:s})}><Icon name="check"/>Применить</button>
      </>}
    </footer>
    {dialog&&<Dialog heading={title[dialog]} close={close} wide={['history','results','paths','preset'].includes(dialog)}>
      {(dialog==='folder'||dialog==='symbol')&&<Picker key={dialog} value={dialog==='folder'?color:colorInk} change={setColor} recent={settings.colors} saved={settings.saved} save={saved=>update({saved})} error={fail}/>}
      {dialog==='paths'&&<><div className="list">{paths.map(p=><div key={p} className="item row"><span className="wrap">{p}</span><button title="Убрать" onClick={()=>setPaths(paths.filter(v=>v!==p))}><Icon name="x"/></button></div>)}</div><button onClick={browse}><Icon name="plus"/>Добавить папки</button></>}
      {dialog==='import'&&<div className="row"><button onClick={()=>importAs(false)}>Значок на папке</button><button onClick={()=>importAs(true)}>Вся иконка</button></div>}
      {dialog==='settings'&&<div className="options">
        <label className="row">Тема<select value={settings.theme} onChange={e=>update({theme:e.target.value})}><option value="dark">Тёмная</option><option value="light">Светлая</option><option value="system">Системная</option></select></label>
        <label className="row">Шрифт<select aria-label="Шрифт" value={settings.font} onChange={e=>update({font:e.target.value as FontName})}>{Object.entries(fonts).map(([id,name])=><option key={id} value={id}>{name}</option>)}</select></label>
        <label className="row">Шаблон<select value={s.template} onChange={e=>change({template:e.target.value as Style['template']})}><option disabled={!stock} value="windows">Windows</option><option value="classic">Классический</option></select></label>
        <label className="row">Меню Проводника<input type="checkbox" checked={menu} onChange={e=>invoke<boolean>('menu',{enabled:e.target.checked}).then(setMenu).catch(fail)}/></label>
        <small>В Windows 11 команда доступна через «Показать дополнительные параметры».</small>
        <small>Данные и значки · %LOCALAPPDATA%\FolderStudio</small>
      </div>}
      {dialog==='history'&&<div className="list">{!history.length&&<div className="empty">История пока пуста</div>}{[...history].reverse().map((entry,i)=><div className="row item" key={i}>
        <img src={entry.preview} width={44} height={44} alt=""/><div className="wrap">{entry.path}<small>{new Date(entry.time).toLocaleString('ru-RU')} · {entry.active?'Сохранено':'Отменено'}</small></div>
        <button onClick={()=>{change(entry.style);setPaths([entry.path]);close()}}>Открыть</button>
        {entry.active&&<button onClick={()=>run({previous:entry.key},[entry.path])}>До изменения</button>}
      </div>)}</div>}
      {dialog==='results'&&<div className="list">{reports.map(r=><div className="row item" key={r.path}><Icon name={r.error?'x':'check'}/><div className="wrap">{r.path}{r.error&&<small>{message(r.error)}</small>}</div></div>)}</div>}
      {dialog==='preset'&&<><div className="row"><button onClick={()=>editPreset('save')}>Сохранить текущий</button><button onClick={()=>invoke<Preset|null>('import_preset').then(p=>{if(p)storePreset(p)}).catch(fail)}>Импорт</button></div>
        <div className="list"><div className="row item">
          <span className="chip" style={{background:defaults.color}}/><div className="wrap">По умолчанию<small>Windows · 100% · −40</small></div>
          <button onClick={()=>{change({...defaults,template:stock?'windows':'classic'});update({library:initialSettings.library});close()}}>Выбрать</button>
        </div><div className="pastel-presets">{palettes.slice(0,2).flat().map((c,i)=><button key={c+i} onClick={()=>{change({...s,color:c});close()}}><span className="chip" style={{background:c}}/>{c}</button>)}</div>{presets.map((p,i)=><div className="row item" key={i}>
          <span className="chip" style={{background:p.style.color}}/><div className="wrap">{p.name}<small>{label(p.style.symbol)}</small></div>
          <button onClick={()=>{change(p.style);close()}}>Выбрать</button>
          <button title="Переименовать" onClick={()=>editPreset('rename',i)}><Icon name="pencil-simple"/></button>
          <button title="Дублировать" onClick={()=>editPreset('duplicate',i)}><Icon name="copy"/></button>
          <button title="Экспорт" onClick={()=>exportFile(p)}><Icon name="download-simple"/></button>
          <button title="Удалить" onClick={()=>update({presets:presets.filter((_,idx)=>idx!==i)})}><Icon name="trash"/></button>
        </div>)}</div></>}
      {(dialog==='save'||dialog==='rename'||dialog==='duplicate')&&<form className="row" onSubmit={e=>{e.preventDefault();storePreset({name:name.trim(),style:dialog==='save'?s:presets[index].style},dialog==='rename'?index:-1)}}>
        <input aria-label="Название" autoFocus maxLength={80} onFocus={e=>e.target.select()} value={name} onChange={e=>setName(e.target.value)}/><button className="primary" disabled={!name.trim()}>Сохранить</button>
      </form>}
      {info&&<small className="notice">{info}</small>}
    </Dialog>}
    {info&&!dialog&&<button className="toast" onClick={()=>setInfo('')} title="Закрыть">{info}<Icon name="x" size={14}/></button>}
  </div>
}
createRoot(document.getElementById('root')!).render(<App/>)

