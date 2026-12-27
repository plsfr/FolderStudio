import {useI18n} from './i18n'
import {useState,useRef,useEffect,type PointerEvent} from 'react'
import {rgb,hex,hsl,hsv,split,valid,palettes,clamp} from './color'
import {Icon} from './icons'
import {toggle} from './model'
type Props={value:string;change:(v:string)=>void;recent:string[];saved:string[];save:(v:string[])=>void;error:(v:string)=>void}
export function Picker({value,change,recent,saved,save,error}:Props){
  const {t}=useI18n()
  const [hue,setHue]=useState(split(value).h)
  const [draft,setDraft]=useState(value)
  useEffect(()=>setDraft(value),[value])
  const [mode,setMode]=useState('RGB')
  const [palette,setPalette]=useState(0)
  const {h,s,v,l,sl}=split(value,hue)
  const point=useRef<HTMLDivElement>(null)
  function pick(c:string){
    setDraft(c);change(c);setHue(split(c,hue).h)
  }
  function move(e:PointerEvent<HTMLDivElement>){
    const box=point.current!.getBoundingClientRect()
    const sat=clamp(100*(e.clientX-box.left)/box.width)
    const bright=clamp(100-100*(e.clientY-box.top)/box.height)
    pick(hsv(h,sat,bright))
  }
  const numbers=mode==='RGB'?rgb(value):[h,sl,l]
  async function eye(){
    const Picker=(window as Window & {EyeDropper?:new()=>{open:()=>Promise<{sRGBHex:string}>}}).EyeDropper
    if(!Picker)return
    try{pick((await new Picker().open()).sRGBHex.toUpperCase())}catch(e){if((e as Error).name!=='AbortError')error(String(e))}
  }
  const swatches=(colors:string[])=> <div className="swatches">{colors.map(c=><button key={c} title={c} aria-label={c} style={{background:c}} onClick={()=>pick(c)}>{value===c&&<Icon name="check" size={14}/>}</button>)}</div>
  return <div className="picker">
    <div className="sv" ref={point} style={{backgroundColor:hsv(h,100,100)}} tabIndex={0} role="slider" aria-label={t("Насыщенность и яркость")} aria-valuenow={Math.round(s)} aria-valuetext={Math.round(s)+'%, '+Math.round(v)+'%'}
      onKeyDown={e=>{if(e.key.startsWith('Arrow')){e.preventDefault();pick(hsv(h,clamp(s+(e.key==='ArrowRight'?1:e.key==='ArrowLeft'?-1:0)),clamp(v+(e.key==='ArrowUp'?1:e.key==='ArrowDown'?-1:0))))}}}
      onPointerDown={e=>{e.currentTarget.setPointerCapture(e.pointerId);move(e)}} onPointerMove={e=>{if(e.currentTarget.hasPointerCapture(e.pointerId))move(e)}}>
      <i style={{left:s+'%',top:100-v+'%'}}/>
    </div>
    <input className="hue" type="range" min="0" max="359" aria-label={t("Оттенок")} value={Math.round(h)} onChange={e=>{setHue(+e.target.value);const c=hsv(+e.target.value,s,v);setDraft(c);change(c)}}/>
    <div className="row">
      <span className="chip" style={{background:value}}/>
      <input className="hex" aria-label="HEX" value={draft} maxLength={7} onBlur={()=>setDraft(value)} onChange={e=>{let c=e.target.value.toUpperCase();if(!c.startsWith('#'))c='#'+c;setDraft(c);if(valid(c))pick(c)}}/>
      {'EyeDropper' in window&&<button title={t("Пипетка")} onClick={eye}><Icon name="eyedropper"/></button>}
      <button title={t(saved.includes(value)?'Удалить из сохранённых':'Сохранить цвет')} className={saved.includes(value)?'selected':''} onClick={()=>save(toggle(saved,value))}><Icon name="bookmark-simple"/></button>
      <select aria-label={t("Модель цвета")} value={mode} onChange={e=>setMode(e.target.value)}><option>RGB</option><option>HSL</option></select>
    </div>
    <div className="row channels">{numbers.map((n,i)=><label key={mode+i}>{mode[i]}<input type="number" min={0} max={mode==='RGB'?255:i===0?359:100} value={Math.round(n)} onChange={e=>{
      const a=[...numbers];a[i]=clamp(+e.target.value,0,mode==='RGB'?255:i===0?359:100)
      if(mode==='HSL'){setHue(a[0]);const c=hsl(a[0],a[1],a[2]);setDraft(c);change(c)}else pick(hex(a))
    }}/></label>)}</div>
    <div className="row palette-tabs">{['Основные','Пастельные','Глубокие','Мои'].map((name,i)=><button key={i} className={i===palette?'selected':''} onClick={()=>setPalette(i)}>{t(name)}</button>)}</div>
    {swatches(palettes[palette]||saved)}
    {recent.length>0&&<><small>{t("Недавние")}</small>{swatches(recent.slice(0,12))}</>}
  </div>
}
