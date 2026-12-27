import fs from 'node:fs'
const groups=JSON.parse(fs.readFileSync('assets/categories.json'))
const rows=JSON.parse(fs.readFileSync('catalog.json'))
for(const row of rows){
 const name=row[0].split(':')[1], words=name.split(/[-_ ]/)
 const search=(name+' '+row[5]).toLowerCase()
 let best='',score=0
 for(const [key,[title,tokens]] of Object.entries(groups)){
   if(['Numbers','Latin','Cyrillic','Greek','Hiragana','Katakana','Chinese','Technical'].includes(key))continue
   const n=tokens.split(' ').reduce((n,t)=>n+(words.includes(t)?6:search.split(/[^a-z0-9]+/).includes(t)?1:0),0)
   if(n>score){best=key;score=n}
 }
 row[4]=best||(row[0].startsWith('5:')?'Brands':row[4] in groups?row[4]:'Miscellaneous')
 row[5]+=' '+groups[row[4]][0].toLowerCase()
}
const extra=JSON.parse(fs.readFileSync('assets/extra-icons.json'))
fs.writeFileSync('catalog.json',JSON.stringify([...rows,...extra]))
console.log('Catalog',rows.length+extra.length,'icons')
