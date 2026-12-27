import fs from 'node:fs'
const words=JSON.parse(fs.readFileSync('assets/translation-words.ru.json'))
const previous=JSON.parse(fs.readFileSync('assets/icon-names.ru.json'))
const rows=JSON.parse(fs.readFileSync('catalog.json'))
const result={}
for(const row of rows){
 if(row[0].startsWith('5:')||row[0].startsWith('6:'))continue
 const name=row[0].split(':')[1].replaceAll('-',' ')
 const value=previous[name]||name.split(' ').map(word=>words[word]||words[word.replace(/s$/,'')]||word).join(' · ')
 result[name]=value[0].toUpperCase()+value.slice(1)
}
fs.writeFileSync('assets/icon-names.ru.json',JSON.stringify(result))
