export type Triple = [number,number,number]
export const clamp=(n:number,lo=0,hi=100)=>Math.min(hi,Math.max(lo,n))
export const valid=(v:string)=>/^#[0-9a-f]{6}$/i.test(v)
export const rgb=(hex:string):Triple=>[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16)) as Triple
export const hex=(c:number[])=>'#'+c.map(n=>Math.round(clamp(n,0,255)).toString(16).padStart(2,'0')).join('').toUpperCase()
export function shade(c:string,p:number){
  return hex(rgb(c).map(n=>n+(p<0?n:255-n)*p/100))
}
export function split(c:string,hue=0){
  const [r,g,b]=rgb(c).map(x=>x/255)
  const max=Math.max(r,g,b),min=Math.min(r,g,b),d=max-min,l=(max+min)/2
  const h=d?((max===r?(g-b)/d:max===g?2+(b-r)/d:4+(r-g)/d)*60+360)%360:hue
  return {h,s:max?100*d/max:0,v:100*max,l:l*100,sl:d?100*d/(1-Math.abs(2*l-1)):0}
}
function compose(h:number,c:number,m:number){
  const x=c*(1-Math.abs(h/60%2-1))
  const sector=Math.floor(h%360/60)
  return hex([[c,x,0],[x,c,0],[0,c,x],[0,x,c],[x,0,c],[c,0,x]][sector].map(n=>255*(n+m)))
}
export function hsv(h:number,s:number,v:number){
  const c=s*v/10000
  return compose(h,c,v/100-c)
}
export function hsl(h:number,s:number,l:number){
  const c=(1-Math.abs(l/50-1))*s/100
  return compose(h,c,l/100-c/2)
}
export const palettes=[
  ['#FFD86A','#FFB36B','#F47A77','#EB83AF','#BD99F5','#8EA3FA','#73BAF9','#70D5DA','#73D9AD','#ABD97B','#D6D8DE','#565B6A'],
  ['#FFD7A5','#FFD1BD','#F7B5B5','#F2B7CB','#DCC1F2','#C3CDFA','#BCDCFF','#BAE8EE','#B4EBD1','#D7EBAB','#ECEAE7','#959BA9'],
  ['#CC861A','#D65A19','#AC3444','#B03061','#783EC1','#4F50C9','#186EC9','#188498','#158562','#59933C','#444953','#272A31']
]

