import {LanguageContext,translate,useI18n,type Language} from './i18n'
import {useEffect,useRef,useState,type ReactNode} from 'react'
import {createRoot} from 'react-dom/client'
import {invoke} from '@tauri-apps/api/core'
import {listen} from '@tauri-apps/api/event'
import {defaults,fonts,initialSettings,recently,type FontName,type Settings,type Style,type Entry,type Report} from './model'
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

type Modal='folder'|'symbol'|'history'|'settings'|'results'|null
type Initial={settings:Settings|null;history:Entry[];windows:boolean;menu:boolean;administrator:boolean;folders:string[]}
type Action='restore'|'undo'|{apply:Style}|{previous:string}
const title:Record<NonNullable<Modal>,string>={folder:'Цвет папки',symbol:'Цвет значка',history:'История',settings:'Настройки',results:'Результаты'}
const sizes=[16,24,32,48,64]
const message=(e:unknown)=>String(e).replace('Protected folder. Select a personal subfolder.','Защищённая папка. Выберите личную папку.').replace('No matching backup. If the folder moved, select it at its new location.','Нет резервной копии. Если папка перемещена, выберите её по новому пути.').replace('desktop.ini changed outside Folder Studio. Review the backup before restoring.','Файл desktop.ini изменён другой программой. Проверьте резервную копию.').replace('Only local fixed drives are supported.','Поддерживаются только локальные диски.').replace('Links and junctions are blocked.','Ссылки и точки соединения не поддерживаются.')
function Dialog({heading,children,close,wide=false}:{heading:string;children:ReactNode;close:()=>void;wide?:boolean}){
  const {t}=useI18n()
  const ref=useRef<HTMLDialogElement>(null)
  useEffect(()=>{const el=ref.current!;el.showModal();return ()=>el.close()},[])
  return <dialog ref={ref} className={wide?'wide':''} onCancel={close} onClick={e=>{if(e.target===ref.current)close()}}>
    <div className="dialog-content"><div className="row heading"><b>{t(heading)}</b><button title={t("Закрыть")} onClick={close}><Icon name="x"/></button></div>{children}</div>
  </dialog>
}
function App(){
  const [settings,setSettings]=useState(initialSettings)
  const t=(text:string)=>translate(text,settings.language)
  const [ready,setReady]=useState(false)
  const [stock,setStock]=useState(true)
  const [menu,setMenu]=useState(false)
  const [administrator,setAdministrator]=useState(false)
  const [images,setImages]=useState<string[]>([])
  const [paths,setPaths]=useState<string[]>([])
  const [picking,setPicking]=useState(false)
  const operationBusy=useRef(false)
  const pickerBusy=useRef(false)
  const selectionRevision=useRef(0)
  const [history,setHistory]=useState<Entry[]>([])
  const [dialog,open]=useState<Modal>(null)
  const [info,setInfo]=useState('')
  const [reports,setReports]=useState<Report[]>([])
  const [total,setTotal]=useState(0)
  const [focus,setFocus]=useState(0)
  const [size,setSize]=useState(256)
  const {style:s}=settings
  useEffect(()=>{document.documentElement.lang=settings.language},[settings.language])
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
    if(!vals.length||operationBusy.current)return
    const revision=++selectionRevision.current
    try{
      const checked=await invoke<string[]>('select',{paths:vals.slice(0,1)})
      if(revision!==selectionRevision.current||operationBusy.current)return
      setPaths(checked.slice(0,1))
      setInfo('')
    }catch(e){fail(e)}
  }
  async function browse(){
    if(pickerBusy.current||operationBusy.current)return
    pickerBusy.current=true;setPicking(true)
    try{await loadPaths(await invoke<string[]>('browse'))}
    catch(e){fail(e)}
    finally{pickerBusy.current=false;setPicking(false)}
  }
  useEffect(()=>{
    invoke<Initial>('initial').then(v=>{
      setStock(v.windows);setMenu(v.menu);setAdministrator(v.administrator);setHistory(v.history)
      void loadPaths(v.folders)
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
    const listeners=[listen<string[]>('folders',e=>loadPaths(e.payload)),listen<Report>('progress',e=>setReports(old=>[...old,e.payload])),listen('busy',()=>setInfo('Дождитесь окончания операции или отмените её.')),listen('elevation',()=>setInfo('Administrator permission is required. Confirm the Windows UAC prompt.'))]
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
    if(operationBusy.current||pickerBusy.current||!folders.length)return
    operationBusy.current=true;selectionRevision.current++
    close();setTotal(folders.length);setReports([]);setInfo('')
    try{
      const [rows,entries]=await invoke<[Report[],Entry[]]>('batch',{paths:folders,action})
      setHistory(entries);setReports(rows)
      const count=rows.filter(r=>!r.error).length
      if(typeof action==='object'&&'apply' in action&&rows.length===folders.length&&count===folders.length)setPaths([])
      setInfo('progress|'+count+'|'+folders.length+'|'+(rows.length<folders.length))
      if(count!==rows.length||folders.length>1)open('results')
    }catch(e){fail(e)}finally{operationBusy.current=false;setTotal(0)}
  }
  async function exportFile(){try{await invoke('export',{style:s})}catch(e){fail(e)}}
  function slider(key:'contrast'|'opacity'|'size'|'x'|'y',name:string,min:number,max:number,unit=''){
    return <label className="slide"><span>{t(name)}</span><input type="range" min={min} max={max} value={s[key]} onChange={e=>change({[key]:+e.target.value})}/><output>{s[key]}{unit}</output></label>
  }
  const current=images[size===256?0:sizes.indexOf(size)+1]
  if(!ready)return <div className="empty">{t(info||'Загрузка Folder Studio…')}</div>
  return <LanguageContext.Provider value={settings.language}><div className={'app '+settings.theme} style={{fontFamily:fonts[settings.font]+', sans-serif'}}>
    <header className="row">
      <img src="/app.png" width={28} height={28} alt=""/><b>Folder Studio</b>
      <span className="spacer"/>
      <select className="language" aria-label="Language / Язык" value={settings.language} onChange={e=>update({language:e.target.value as Language})}><option value="en">EN</option><option value="ru">RU</option></select>
      <button onClick={()=>open('history')}><Icon name="clock-counter-clockwise"/>{t("История")}</button>
      <button title={t("Настройки")} onClick={()=>open('settings')}><Icon name="gear"/></button>
    </header>
    <div className="row folders">
      <button className="path" aria-label={t('Выбрать папку')} title={paths[0]||t('Выбрать папку')} disabled={working||picking} onClick={browse}>
        <Icon name="folder" size={20}/><span className="ellipsis">{paths[0]||t('Выберите папку или перетащите её сюда')}</span>
        <Icon name="folder-open" size={18}/>
      </button>
    </div>
    <main>
      <section className="editor">
        <div className="preview">
          <div className="big"><img alt={t("Предпросмотр папки")} src={current} style={{width:size===256?'100%':size,height:size===256?'100%':size}}/></div>
          <div className="row scales">{sizes.map((n,i)=><button key={n} className={n===size?'selected':''} title={n+' × '+n} onClick={()=>setSize(n===size?256:n)}><img src={images[i+1]} width={n} height={n} alt={n+' px'}/></button>)}</div>
        </div>
        <div className="controls" role="region" aria-label={t('Настройки оформления')} tabIndex={0}>
          {!whole&&<><div className="row"><b>{t("Цвет папки")}</b><span className="spacer"/><button className="color" onClick={()=>open('folder')}><span className="chip" style={{background:color}}/>{color}<Icon name="caret-down" size={13}/></button></div>
          <div className="quick">{palettes[0].map(c=><button key={c} title={c} aria-label={c} className={color===c?'chosen':''} style={{background:c}} onClick={()=>update({style:{...s,color:c},colors:recently(settings.colors,c,32)})}/>)}</div><Picker value={color} change={c=>update({style:{...s,color:c},colors:recently(settings.colors,c,32)})} recent={settings.colors} saved={settings.saved} save={saved=>update({saved})} error={fail}/></>}
          <div className="row symbol-head"><b>{t(whole?'Изображение':'Значок')}</b><span className="spacer"/><button onClick={()=>setFocus(v=>v+1)}><Icon name="magnifying-glass" size={15}/>{t("Выбрать значок")}</button>
            {symbol&&<button title={t("Убрать значок")} onClick={()=>choose('')}><Icon name="x" size={15}/></button>}</div>
          {symbol&&<>
            <div className="row">
              <button className="color" onClick={()=>open('symbol')}><span className="chip" style={{background:colorInk}}/>{original?t('Исходный'):colorInk}<Icon name="caret-down" size={13}/></button>
              <button className={!original&&!tint?'selected':''} onClick={()=>change({original:false,tint:null})}>{t("Авто")}</button>
              {custom&&<button className={original?'selected':''} onClick={()=>change({original:true})}>{t("Оригинал")}</button>}
              <span className="spacer"/><button title={t("Сбросить параметры значка")} onClick={()=>change({contrast:defaults.contrast,tint:null,x:0,y:0,size:defaults.size,opacity:100,original:whole})}><Icon name="arrow-counter-clockwise"/></button>
            </div>
            {!original&&!tint&&slider('contrast','Контраст',-100,100)}
            {slider('size','Размер',10,150,'%')}
            {slider('opacity','Прозрачность',0,100,'%')}
            {slider('x','По горизонтали',-100,100)}
            {slider('y','По вертикали',-100,Math.max(100,s.y))}
          </>}
        </div>
      </section>
      <Catalog settings={settings} update={update} choose={choose} focus={focus}/>
    </main>
    <footer className="row">
      <button onClick={()=>exportFile()}><Icon name="download-simple"/>ICO</button>
      <span className="spacer"/>
      {working?<><progress max={total} value={reports.length}/><small>{reports.length} / {total}</small><button onClick={()=>invoke('cancel')}>{settings.language==='ru'?'Отмена':'Cancel'}</button></>:<>
        <button disabled={!paths.length||picking} onClick={()=>run('undo')} title={t("Отменить последнее изменение")}><Icon name="arrow-counter-clockwise"/>{t("Отменить")}</button>
        <button disabled={!paths.length||picking} onClick={()=>run('restore')}>{t("Восстановить")}</button>
        <button className="primary" disabled={!paths.length||picking} onClick={()=>run({apply:s})}><Icon name="check"/>{t("Применить")}</button>
      </>}
    </footer>
    {dialog&&<Dialog heading={title[dialog]} close={close} wide={['history','results'].includes(dialog)}>
      {(dialog==='folder'||dialog==='symbol')&&<Picker key={dialog} value={dialog==='folder'?color:colorInk} change={setColor} recent={settings.colors} saved={settings.saved} save={saved=>update({saved})} error={fail}/>}
      {dialog==='settings'&&<div className="options">
        <div className="row"><span>{t('Права')}</span><span className="spacer"/><span>{t(administrator?'Администратор':'Обычный пользователь')}</span></div>
        <label className="row">{t("Тема")}<select value={settings.theme} onChange={e=>update({theme:e.target.value})}><option value="dark">{t("Тёмная")}</option><option value="light">{t("Светлая")}</option><option value="system">{t("Системная")}</option></select></label>
        <label className="row">{t("Шрифт")}<select aria-label={t("Шрифт")} value={settings.font} onChange={e=>update({font:e.target.value as FontName})}>{Object.entries(fonts).map(([id,name])=><option key={id} value={id}>{name}</option>)}</select></label>
        <label className="row">{t("Шаблон")}<select value={s.template} onChange={e=>change({template:e.target.value as Style['template']})}><option disabled={!stock} value="windows">Windows</option><option value="classic">{t("Классический")}</option></select></label>
        <label className="row">{t("Меню Проводника")}<input type="checkbox" checked={menu} onChange={e=>invoke<boolean>('menu',{enabled:e.target.checked}).then(setMenu).catch(fail)}/></label>
        <small>{t("В Windows 11 команда доступна через «Показать дополнительные параметры».")}</small>
        <small>{t("Данные и значки · %LOCALAPPDATA%\\FolderStudio")}</small>
      </div>}
      {dialog==='history'&&<div className="list">{!history.length&&<div className="empty">{t("История пока пуста")}</div>}{[...history].reverse().map((entry,i)=><div className="row item" key={i}>
        <img src={entry.preview} width={44} height={44} alt=""/><div className="wrap">{entry.path}<small>{new Date(entry.time).toLocaleString(settings.language==='ru'?'ru-RU':'en-US')} · {t(entry.active?'Сохранено':'Отменено')}</small></div>
        <button onClick={()=>{change(entry.style);setPaths([entry.path]);close()}}>{t("Открыть")}</button>
        {entry.active&&<button onClick={()=>run({previous:entry.key},[entry.path])}>{t("До изменения")}</button>}
      </div>)}</div>}
      {dialog==='results'&&<div className="list">{reports.map(r=><div className="row item" key={r.path}><Icon name={r.error?'x':'check'}/><div className="wrap">{r.path}{r.error&&<small>{t(message(r.error))}</small>}</div></div>)}</div>}
      {info&&<small className="notice">{t(info)}</small>}
    </Dialog>}
    {info&&!dialog&&<button className="toast" onClick={()=>setInfo('')} title={t("Закрыть")}>{t(info)}<Icon name="x" size={14}/></button>}
  </div></LanguageContext.Provider>
}
createRoot(document.getElementById('root')!).render(<App/>)

